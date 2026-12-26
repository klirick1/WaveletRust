// Android platform build only. A line-oriented process protocol for the Rust service.
#include <media/AudioEffect.h>
#include <system/audio_effect.h>
#include <system/audio_effects/effect_equalizer.h>
#include <cstdint>
#include <cstring>
#include <iostream>
#include <sstream>
#include <string>

using namespace android;

static bool get_value(AudioEffect& effect, uint32_t key, int band, void* value, uint32_t size) {
    alignas(effect_param_t) uint8_t storage[sizeof(effect_param_t) + 16] = {};
    auto* p = reinterpret_cast<effect_param_t*>(storage);
    p->psize = band < 0 ? 4 : 8;
    p->vsize = size;
    std::memcpy(p->data, &key, 4);
    if (band >= 0) std::memcpy(p->data + 4, &band, 4);
    if (effect.getParameter(p) != NO_ERROR || p->status != NO_ERROR || p->vsize != size) return false;
    std::memcpy(value, p->data + p->psize, size);
    return true;
}

static void print_caps(AudioEffect& effect) {
    uint16_t count = 0;
    int16_t range[2] = {};
    if (!get_value(effect, EQ_PARAM_NUM_BANDS, -1, &count, sizeof(count)) ||
        !get_value(effect, EQ_PARAM_LEVEL_RANGE, -1, range, sizeof(range)) ||
        count == 0 || count > 32 || range[0] > range[1]) {
        std::cout << "ERR caps" << std::endl;
        return;
    }
    std::cout << "CAPS " << range[0] << " " << range[1];
    for (int i = 0; i < count; ++i) {
        uint32_t hz_milli = 0;
        if (!get_value(effect, EQ_PARAM_CENTER_FREQ, i, &hz_milli, sizeof(hz_milli))) {
            std::cout << " 0";
        } else std::cout << " " << hz_milli;
    }
    std::cout << std::endl;
}

// effect_param_t has a flexible payload. Align the parameter and value fields.
static status_t set_band(AudioEffect& effect, uint32_t band, int16_t level) {
    alignas(effect_param_t) uint8_t storage[sizeof(effect_param_t) + 12] = {};
    auto* p = reinterpret_cast<effect_param_t*>(storage);
    p->psize = 8;
    p->vsize = sizeof(level);
    const uint32_t key = 2; // EQ_PARAM_BAND_LEVEL
    std::memcpy(p->data, &key, sizeof(key));
    std::memcpy(p->data + 4, &band, sizeof(band));
    std::memcpy(p->data + 8, &level, sizeof(level));
    status_t result = effect.setParameter(p);
    return result == NO_ERROR ? p->status : result;
}

int main(int argc, char** argv) {
    int session = 0;
    int priority = 0;
    if (argc > 1) {
        char* end = nullptr;
        long value = std::strtol(argv[1], &end, 10);
        if (!end || *end || value < 0 || value > INT32_MAX) return 2;
        session = static_cast<int>(value);
    }
    if (argc > 2) {
        if (std::strcmp(argv[2], "101") != 0) return 2;
        priority = 101;
    }
    android::content::AttributionSourceState source;
    sp<AudioEffect> effect = new AudioEffect(source);
    // Standard Android equalizer type; the ROM must provide an implementation.
    status_t status = effect->set("0bed4300-ddd6-11db-8f34-0002a5d5c51b", nullptr, priority, nullptr, static_cast<audio_session_t>(session));
    // Do not issue commands without initial control of the shared effect.
    if (status == ALREADY_EXISTS) {
        std::cout << "ERR control busy" << std::endl;
        return 1;
    }
    if (status != NO_ERROR) {
        std::cout << "ERR init " << status << std::endl;
        return 1;
    }
    std::cout << "OK ready" << std::endl;
    bool enabled_by_us = false;
    std::string line;
    while (std::getline(std::cin, line)) {
        std::istringstream input(line);
        std::string cmd, extra;
        input >> cmd;
        if (cmd == "quit") break;
        if (cmd == "caps") { print_caps(*effect); continue; }
        if (cmd == "on" || cmd == "off") {
            if (input >> extra) { std::cout << "ERR syntax" << std::endl; continue; }
            status = effect->setEnabled(cmd == "on");
            if (status == NO_ERROR) enabled_by_us = cmd == "on";
        } else if (cmd == "band") {
            unsigned band;
            int mb;
            if (!(input >> band >> mb) || (input >> extra) || band > 255 || mb < -1500 || mb > 1500) {
                std::cout << "ERR syntax" << std::endl;
                continue;
            }
            status = set_band(*effect, band, static_cast<int16_t>(mb));
        } else { std::cout << "ERR command" << std::endl; continue; }
        if (status == NO_ERROR) std::cout << "OK" << std::endl;
        else std::cout << "ERR effect " << status << std::endl;
    }
    if (enabled_by_us && effect->initCheck() == NO_ERROR) effect->setEnabled(false);
    return 0;
}
