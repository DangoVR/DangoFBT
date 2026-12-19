#include <DriverKit/IOUserServer.h>
#include <DriverKit/IOLib.h>
#include <DriverKit/IOBufferMemoryDescriptor.h>
#include <DriverKit/IODispatchQueue.h>
#include <DriverKit/IOTimerDispatchSource.h>
#include <DriverKit/OSData.h>
#include <USBDriverKit/AppleUSBDescriptorParsing.h>
#include <USBDriverKit/IOUSBHostDevice.h>
#include <USBDriverKit/IOUSBHostFamilyDefinitions.h>
#include <USBDriverKit/IOUSBHostInterface.h>
#include <USBDriverKit/IOUSBHostPipe.h>
#include <USBDriverKit/USBDriverKitDefs.h>

#include "SlimeNRFClient.h"
#include "SlimeNRFDriver.h"
#include "Protocol.h"
#include <time.h>

using namespace SlimeNRF;

namespace {
struct Transfer {
    IOReturn status;
    uint32_t bytes;
    bool done;

    // Called on USBCompletion. A poll deadline is independent of USB status.
    kern_return_t wait(IODispatchQueue *queue, uint32_t timeoutMs) {
        const auto deadline = clock_gettime_nsec_np(CLOCK_UPTIME_RAW) + timeoutMs * 1000000ULL;
        while (!done) {
            const auto result = queue->SleepWithDeadline(this, kIOTimerClockUptimeRaw, deadline);
            if (!done && result != kIOReturnSuccess) return result;
        }
        return kIOReturnSuccess;
    }
};

struct Endpoint {
    IOUSBHostPipe *pipe;
    IOBufferMemoryDescriptor *buffer;
    uint8_t *data;

    kern_return_t prepare(IOUSBHostInterface *usb, uint8_t address) {
        // The output pipe is optional. Control SET_REPORT still uses a DMA buffer.
        auto status = address ? usb->CopyPipe(address, &pipe) : kIOReturnSuccess;
        // The driver fills output reports and reads input reports on the CPU.
        // An OUT-only buffer can have a read-only mapping on iPadOS.
        if (status == kIOReturnSuccess)
            status = usb->CreateIOBuffer(kIOMemoryDirectionInOut, ReportSize, &buffer);
        if (status == kIOReturnSuccess) status = buffer->SetLength(ReportSize);
        IOAddressSegment range = {};
        if (status == kIOReturnSuccess) status = buffer->GetAddressRange(&range);
        if (status != kIOReturnSuccess) return status;
        if (!range.address || range.length < ReportSize) return kIOReturnNoMemory;
        data = reinterpret_cast<uint8_t *>(range.address);
        return kIOReturnSuccess;
    }

    kern_return_t submit(OSAction *action) {
        *static_cast<Transfer *>(action->GetReference()) = {};
        return pipe->AsyncIO(buffer, ReportSize, action, 0);
    }

    void close() {
        OSSafeReleaseNULL(pipe);
        OSSafeReleaseNULL(buffer);
        data = nullptr;
    }
};
} // namespace

struct SlimeNRFDriver_IVars {
    IOLock *lock;
    IODispatchQueue *completion;
    IOUSBHostInterface *usb;
    Endpoint in, out;
    OSAction *readAction;
    bool writeAbortFailed;
    uint8_t interfaceNumber;
    uint8_t description[ReportSize];
    uint32_t descriptionSize;

    kern_return_t readReport(SlimeNRFDriver *driver, uint32_t timeoutMs, IOUserClientMethodArguments *args);
    kern_return_t writeInterrupt(SlimeNRFDriver *driver, uint32_t &bytes);

    kern_return_t configure() {
        IOUSBHostDevice *device = nullptr;
        auto status = usb->CopyDevice(&device);
        if (status != kIOReturnSuccess) return status;
        const auto *info = device->CopyDeviceDescriptor();
        device->release();
        if (!info) return kIOReturnNoDevice;
        const auto *serial = info->iSerialNumber ? usb->CopyStringDescriptor(info->iSerialNumber) : nullptr;
        descriptionSize = describe(description, info->idVendor, info->idProduct,
                                   reinterpret_cast<const uint8_t *>(serial), serial ? serial->bLength : 0);
        if (serial) IOUSBHostFreeDescriptor(serial);
        IOUSBHostFreeDescriptor(info);
        if (!descriptionSize) return kIOReturnUnsupported;

        const auto *config = usb->CopyConfigurationDescriptor();
        if (!config) return kIOReturnNoDevice;
        const auto *iface = usb->GetInterfaceDescriptor(config);
        uint8_t input = 0, output = 0;
        if (iface && iface->bInterfaceClass == 3 && iface->bInterfaceProtocol == 0) {
            interfaceNumber = iface->bInterfaceNumber;
            const IOUSBDescriptorHeader *cursor = nullptr;
            while (const auto *ep = IOUSBGetNextEndpointDescriptor(config, iface, cursor)) {
                cursor = reinterpret_cast<const IOUSBDescriptorHeader *>(ep);
                if ((ep->bmAttributes & 3) != 3) continue; // Interrupt endpoints only.
                auto &address = (ep->bEndpointAddress & 0x80) ? input : output;
                if (!address) address = ep->bEndpointAddress;
            }
        }
        IOUSBHostFreeDescriptor(config);
        if (!input) return kIOReturnUnsupported;
        status = in.prepare(usb, input);
        return status == kIOReturnSuccess ? out.prepare(usb, output) : status;
    }

    kern_return_t cancelRead() {
        OSAction *action = readAction;
        if (!action) return kIOReturnSuccess;
        const auto status = action->Cancel(^{ action->release(); });
        if (status == kIOReturnSuccess) readAction = nullptr;
        return status;
    }

    void disconnect(IOService *driver) {
        if (!usb) return;
        usb->Close(driver, 0);
        usb = nullptr;
        cancelRead();
        in.close();
        out.close();
    }
};

bool SlimeNRFDriver::init() {
    if (!IOService::init()) return false;
    ivars = IONewZero(SlimeNRFDriver_IVars, 1);
    if (!ivars) return false;
    ivars->lock = IOLockAlloc();
    return ivars->lock != nullptr;
}

void SlimeNRFDriver::free() {
    if (ivars) {
        OSSafeReleaseNULL(ivars->completion);
        IOLockFreeZero(ivars->lock);
        IODelete(ivars, SlimeNRFDriver_IVars, 1);
    }
    IOService::free();
}

kern_return_t IMPL(SlimeNRFDriver, Start) {
    auto status = Start(provider, SUPERDISPATCH);
    if (status != kIOReturnSuccess) return status;
    // Stop can hold the service queue while waiting for the transfer lock.
    // SleepWithDeadline must release USBCompletion so TransferComplete can run.
    IODispatchQueue *queue = nullptr;
    status = IODispatchQueue::Create("USBCompletion", kIODispatchQueueReentrant, 0, &queue);
    if (status == kIOReturnSuccess) {
        status = SetDispatchQueue("USBCompletion", queue);
        ivars->completion = queue;
    }
    auto *usb = OSDynamicCast(IOUSBHostInterface, provider);
    if (status == kIOReturnSuccess)
        status = usb ? usb->Open(this, 0, nullptr) : kIOReturnUnsupported;
    if (status == kIOReturnSuccess) {
        ivars->usb = usb;
        status = ivars->configure();
    }
    if (status == kIOReturnSuccess) status = SetName("dev.dangovr.dangofbt.SlimeNRF");
    if (status == kIOReturnSuccess) status = RegisterService();
    if (status != kIOReturnSuccess) {
        ivars->disconnect(this);
        Stop(provider, SUPERDISPATCH);
    }
    return status;
}

kern_return_t IMPL(SlimeNRFDriver, Stop) {
    IOLockLock(ivars->lock);
    ivars->disconnect(this);
    IOLockUnlock(ivars->lock);
    return Stop(provider, SUPERDISPATCH);
}

kern_return_t IMPL(SlimeNRFDriver, NewUserClient) {
    if (type != 0) return kIOReturnUnsupported;
    IOService *service = nullptr;
    auto status = Create(this, "UserClientProperties", &service);
    if (status != kIOReturnSuccess) return status;
    *userClient = OSDynamicCast(SlimeNRFClient, service);
    if (*userClient) return kIOReturnSuccess;
    service->release();
    return kIOReturnUnsupported;
}

// Never take the client's transfer lock in this callback.
void IMPL(SlimeNRFDriver, TransferComplete) {
    auto *result = static_cast<Transfer *>(action->GetReference());
    *result = {status, actualByteCount, true};
    ivars->completion->Wakeup(result);
}

kern_return_t SlimeNRFDriver_IVars::writeInterrupt(SlimeNRFDriver *driver, uint32_t &bytes) {
    OSAction *action = nullptr;
    auto status = driver->CreateActionTransferComplete(sizeof(Transfer), &action);
    if (status != kIOReturnSuccess) return status;
    auto *result = static_cast<Transfer *>(action->GetReference());
    status = out.submit(action);
    if (status == kIOReturnSuccess) {
        status = completion->RunAction(^kern_return_t {
            return result->wait(completion, WriteTimeoutMs);
        });
        if (status == kIOReturnSuccess) {
            bytes = result->bytes;
            status = result->status;
        } else if (out.pipe->Abort(kIOUSBAbortSynchronous, kIOReturnAborted, nullptr) != kIOReturnSuccess) {
            // The controller may still own the output buffer.
            writeAbortFailed = true;
            status = kIOReturnNoDevice;
        }
    }
    action->Cancel(^{ action->release(); });
    return status;
}

static kern_return_t respond(IOUserClientMethodArguments *args, const uint8_t *data, uint32_t size) {
    if (size > ReportSize) return kIOReturnOverrun;
    // Without an explicit empty OSData the caller can see its original 64-byte capacity.
    args->structureOutput = size ? OSData::withBytes(data, size) : OSData::withCapacity(1);
    return args->structureOutput ? kIOReturnSuccess : kIOReturnNoMemory;
}

kern_return_t SlimeNRFDriver_IVars::readReport(SlimeNRFDriver *driver, uint32_t timeoutMs,
                                               IOUserClientMethodArguments *args) {
    // Keep one interrupt IN pending across client polls, including idle timeouts.
    // Repeated aborts can discard the very first registration from a receiver.
    if (!readAction) {
        auto status = driver->CreateActionTransferComplete(sizeof(Transfer), &readAction);
        if (status != kIOReturnSuccess) return status;
        status = in.submit(readAction);
        if (status != kIOReturnSuccess) {
            OSSafeReleaseNULL(readAction);
            return status;
        }
    }
    return completion->RunAction(^kern_return_t {
        auto *result = static_cast<Transfer *>(readAction->GetReference());
        const auto wait = result->wait(completion, timeoutMs);
        if (wait == kIOReturnTimeout) return respond(args, nullptr, 0);
        if (wait != kIOReturnSuccess) return wait;
        if (result->status != kIOReturnSuccess) {
            const auto error = result->status;
            OSSafeReleaseNULL(readAction);
            return error;
        }
        // Copy the report before returning the DMA buffer to USB. If resubmission
        // fails the next poll can retry without losing the completed report.
        auto status = respond(args, in.data, result->bytes);
        if (in.submit(readAction) != kIOReturnSuccess) OSSafeReleaseNULL(readAction);
        return status;
    });
}

kern_return_t SlimeNRFDriver::Handle(uint64_t selector, IOUserClientMethodArguments *args) {
    if (!IOLockTryLock(ivars->lock)) return kIOReturnBusy;
    struct Unlock {
        IOLock *lock;
        ~Unlock() { IOLockUnlock(lock); }
    } unlock{ivars->lock};
    if (!ivars->usb || ivars->writeAbortFailed) return kIOReturnNoDevice;
    if (selector == Describe) {
        // Attach precedes hello. Drain DMA and retire even a completed read from the last session.
        if (ivars->readAction) {
            auto status = ivars->in.pipe->Abort(kIOUSBAbortSynchronous, kIOReturnAborted, nullptr);
            if (status != kIOReturnSuccess) return status;
            status = ivars->cancelRead();
            if (status != kIOReturnSuccess) return status;
        }
        return respond(args, ivars->description, ivars->descriptionSize);
    }
    const auto *input = static_cast<const uint8_t *>(args->structureInput->getBytesNoCopy());
    if (selector == Read) return ivars->readReport(this, readTimeoutMs(input), args);

    uint32_t bytes = 0;
    outputReport(ivars->out.data, input);
    kern_return_t status;
    if (ivars->out.pipe) {
        status = ivars->writeInterrupt(this, bytes);
    } else {
        // HID SET_REPORT(Output, report ID 0) for receivers without interrupt OUT.
        uint16_t transferred = 0;
        status = ivars->usb->DeviceRequest(0x21, 9, 0x0200, ivars->interfaceNumber,
                                            ReportSize, ivars->out.buffer, &transferred, WriteTimeoutMs);
        if (status == kUSBHostReturnPipeStalled) return kIOReturnUnsupported;
        bytes = transferred;
    }
    if (status != kIOReturnSuccess) return status;
    return bytes == ReportSize ? kIOReturnSuccess : kIOReturnUnderrun;
}

kern_return_t SlimeNRFClient::ExternalMethod(uint64_t selector, IOUserClientMethodArguments *args,
                                             const IOUserClientMethodDispatch *, OSObject *, void *) {
    if (!args || args->completion || args->scalarInputCount || args->scalarOutputCount ||
        args->structureInputDescriptor || args->structureOutputDescriptor) return kIOReturnBadArgument;
    const auto *data = args->structureInput;
    const auto *input = data ? static_cast<const uint8_t *>(data->getBytesNoCopy()) : nullptr;
    if (!validRequest(selector, input, data ? data->getLength() : 0, args->structureOutputMaximumSize))
        return kIOReturnBadArgument;
    auto *driver = OSDynamicCast(SlimeNRFDriver, GetProvider());
    if (!driver) return kIOReturnNoDevice;
    return driver->Handle(selector, args);
}
