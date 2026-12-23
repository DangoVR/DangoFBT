// Host-side checks for the DriverKit boundary. No USB device or iOS SDK needed.
#include "../SlimeNRF/Protocol.h"
#include <assert.h>

using namespace SlimeNRF;

static void descriptor() {
    uint8_t bytes[64] = {};
    const uint8_t serial[] = {6, 3, 'A', 0, '7', 0};
    const uint8_t receiver[] = {1, 0x09, 0x12, 0x90, 0x76, 'A', '7'};
    assert(describe(bytes, 0x1209, 0x7690, serial, sizeof(serial)) == sizeof(receiver));
    assert(memcmp(bytes, receiver, sizeof(receiver)) == 0);
    assert(describe(bytes, 0x1209, 0x7692, nullptr, 0) == 5 && bytes[3] == 0x92);
    assert(describe(bytes, 0x1209, 0x7691, nullptr, 0) == 0);
    assert(describe(bytes, 0xffff, 0x7690, nullptr, 0) == 0);

    const uint8_t invalid[] = {6, 3, 'A', 0, 0, 1};
    assert(describe(bytes, 0x1209, 0x7690, invalid, sizeof(invalid)) == 5);
    assert(describe(bytes, 0x1209, 0x7690, serial, 5) == 5);
    uint8_t longest[122] = {120, 3};
    for (unsigned i = 2; i < sizeof(longest); i += 2) longest[i] = '9';
    assert(describe(bytes, 0x1209, 0x7690, longest, 120) == 64 && bytes[63] == '9');
    longest[0] = 122;
    assert(describe(bytes, 0x1209, 0x7690, longest, 122) == 5);
}

static void userClient() {
    uint8_t request[64] = {};
    assert(validRequest(0, nullptr, 0, 64));
    assert(!validRequest(0, request, 1, 64));
    assert(!validRequest(0, nullptr, 0, 4));
    assert(validRequest(1, request, 4, 64));
    assert(!validRequest(1, nullptr, 4, 64));
    assert(!validRequest(1, request, 3, 64));
    assert(!validRequest(1, request, 4, 63));
    assert(!validRequest(3, nullptr, 0, 0));
    assert(readTimeoutMs(request) == 0);
    request[0] = 42;
    assert(readTimeoutMs(request) == 42);
    request[1] = 1;
    assert(readTimeoutMs(request) == 100);
    memset(request, 0xff, 4);
    assert(readTimeoutMs(request) == 100);
}

static void writeReport() {
    uint8_t hello[64] = {1, 204, 3, 1, 1};
    assert(validRequest(2, hello, sizeof(hello), 0));
    assert(!validRequest(2, hello, 63, 0));
    assert(!validRequest(2, hello, 64, 1));
    assert(!validRequest(2, nullptr, 64, 0));
    uint8_t usb[64];
    memset(usb, 0xff, sizeof(usb));
    outputReport(usb, hello);
    const uint8_t expected[64] = {1, 204, 3, 1, 1};
    assert(memcmp(usb, expected, sizeof(usb)) == 0);
    uint8_t fwQuery[64] = {0xF0, 0xFE};
    assert(validRequest(2, fwQuery, sizeof(fwQuery), 0));
    outputReport(usb, fwQuery);
    assert(usb[0] == 0xF0 && usb[1] == 0xFE && usb[63] == 0);
}

int main() {
    descriptor();
    userClient();
    writeReport();
}
