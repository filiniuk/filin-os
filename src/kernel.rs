#![no_std]
#![no_main]

use core::ffi::c_void;
use core::panic::PanicInfo;

type EfiStatus = usize;
type EfiHandle = *mut c_void;
type EfiBoolean = u8;

const EFI_ERROR_BIT: usize = 1 << (usize::BITS - 1);
const EFI_NOT_READY: EfiStatus = EFI_ERROR_BIT | 6;

#[repr(C)]
pub struct EfiTableHeader {
    signature: u64,
    revision: u32,
    header_size: u32,
    crc32: u32,
    reserved: u32,
}

#[repr(C)]
pub struct EfiInputKey {
    scan_code: u16,
    unicode_char: u16,
}

#[repr(C)]
pub struct EfiSimpleTextInputProtocol {
    reset: unsafe extern "efiapi" fn(*mut Self, EfiBoolean) -> EfiStatus,

    read_key_stroke: unsafe extern "efiapi" fn(*mut Self, *mut EfiInputKey) -> EfiStatus,

    wait_for_key: *mut c_void,
}

#[repr(C)]
pub struct EfiSimpleTextOutputProtocol {
    reset: unsafe extern "efiapi" fn(*mut Self, EfiBoolean) -> EfiStatus,

    output_string: unsafe extern "efiapi" fn(*mut Self, *const u16) -> EfiStatus,
}

#[repr(C)]
pub struct EfiSystemTable {
    hdr: EfiTableHeader,
    firmware_vendor: *mut u16,
    firmware_revision: u32,

    console_in_handle: EfiHandle,
    con_in: *mut EfiSimpleTextInputProtocol,

    console_out_handle: EfiHandle,
    con_out: *mut EfiSimpleTextOutputProtocol,

    standard_error_handle: EfiHandle,
    std_err: *mut EfiSimpleTextOutputProtocol,

    runtime_services: *mut c_void,
    boot_services: *mut c_void,

    number_of_table_entries: usize,
    configuration_table: *mut c_void,
}

static mut ST: *mut EfiSystemTable = core::ptr::null_mut();

fn efi_error(status: EfiStatus) -> bool {
    status & EFI_ERROR_BIT != 0
}

#[unsafe(no_mangle)]
pub extern "efiapi" fn efi_main(
    _image_handle: EfiHandle,
    system_table: *mut EfiSystemTable,
) -> EfiStatus {
    unsafe {
        ST = system_table;

        let con_out = (*ST).con_out;
        let con_in = (*ST).con_in;

        // UTF-16: "Hello World\r\n\0"
        let message: [u16; 18] = [
            72, 72, 72, 72, 72, 101, 108, 108, 111, 32, 87, 111, 114, 108, 100, 13, 10, 0,
        ];

        // Вывод сообщения.
        let mut status = ((*con_out).output_string)(con_out, message.as_ptr());

        if efi_error(status) {
            return status;
        }

        // Очистка буфера клавиатуры.
        status = ((*con_in).reset)(con_in, 0);

        if efi_error(status) {
            return status;
        }

        let mut key = EfiInputKey {
            scan_code: 0,
            unicode_char: 0,
        };

        // Ожидание нажатия клавиши.
        loop {
            status = ((*con_in).read_key_stroke)(con_in, &mut key);

            if status != EFI_NOT_READY {
                break;
            }
        }

        status
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
