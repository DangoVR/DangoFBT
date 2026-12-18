#pragma once

#include <stdint.h>
#include <string.h>

// Wire contract shared with ext/dangofbt-native/src/ios_hid.rs.
namespace SlimeNRF {
enum Method : uint64_t { Describe = 0, Read = 1, Write = 2 };
constexpr uint32_t ReportSize = 64;
constexpr uint32_t WriteTimeoutMs = 250;

inline bool validRequest(uint64_t selector, const uint8_t *input, uint64_t size, uint64_t capacity) {
    switch (selector) {
        case Describe: return !size && capacity == ReportSize;
        case Read: return input && size == 4 && capacity == ReportSize;
        case Write: return input && size == ReportSize && !input[0] && !capacity;
        default: return false;
    }
}

inline uint32_t readTimeoutMs(const uint8_t *input) {
    // The Rust worker polls at 100 ms, even if a client asks for a longer wait.
    return input[1] || input[2] || input[3] || input[0] > 100 ? 100 : input[0];
}

inline void outputReport(uint8_t *dest, const uint8_t *command) {
    // Like hidapi, drop the synthetic report ID for an unnumbered USB report.
    memcpy(dest, command + 1, ReportSize - 1);
    dest[ReportSize - 1] = 0;
}

inline uint32_t describe(uint8_t *dest, uint16_t vendor, uint16_t product,
                         const uint8_t *serial, uint32_t length) {
    if (vendor != 0x1209 || (product != 0x7690 && product != 0x7692)) return 0;
    dest[0] = 1;
    dest[1] = 0x09;
    dest[2] = 0x12;
    dest[3] = static_cast<uint8_t>(product);
    dest[4] = 0x76;
    // SlimeNRF serial numbers are ASCII in a USB UTF-16LE string descriptor.
    // Omit invalid/oversized serials instead of registering a partial identity.
    if (!serial || length < 2 || length % 2 || length > 2 + 2 * (ReportSize - 5)
        || serial[0] != length || serial[1] != 3) return 5;
    for (uint32_t i = 2; i < length; i += 2) {
        if (serial[i + 1] || serial[i] < 0x20 || serial[i] > 0x7e) return 5;
        dest[5 + (i - 2) / 2] = serial[i];
    }
    return 5 + (length - 2) / 2;
}
} // namespace SlimeNRF
