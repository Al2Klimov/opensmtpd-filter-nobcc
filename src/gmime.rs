#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case)]
#![allow(dead_code, unnecessary_transmutes, clippy::all)]

mod ffi {
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}

use std::ffi::CStr;
use std::sync::Once;

static INIT: Once = Once::new();

/// Addresses of the To and Cc headers of an eMail, parsed by GMime.
pub(crate) struct Recipients(Vec<String>);

impl Recipients {
    pub(crate) fn parse(mail: &[u8]) -> Option<Self> {
        INIT.call_once(|| unsafe { ffi::g_mime_init() });

        let mut addrs = Vec::<String>::new();

        unsafe {
            let stream =
                ffi::g_mime_stream_mem_new_with_buffer(mail.as_ptr() as *const _, mail.len());
            let parser = ffi::g_mime_parser_new_with_stream(stream);
            ffi::g_object_unref(stream as *mut _);

            let message = ffi::g_mime_parser_construct_message(parser, std::ptr::null_mut());
            ffi::g_object_unref(parser as *mut _);

            if message.is_null() {
                return None;
            }

            for kind in [
                ffi::GMimeAddressType::GMIME_ADDRESS_TYPE_TO,
                ffi::GMimeAddressType::GMIME_ADDRESS_TYPE_CC,
            ] {
                collect(ffi::g_mime_message_get_addresses(message, kind), &mut addrs);
            }

            ffi::g_object_unref(message as *mut _);
        }

        Some(Self(addrs))
    }

    pub(crate) fn contains(&self, addr: &str) -> bool {
        self.0.iter().any(|a| a.eq_ignore_ascii_case(addr))
    }
}

unsafe fn collect(list: *mut ffi::InternetAddressList, out: &mut Vec<String>) {
    if list.is_null() {
        return;
    }

    unsafe {
        for i in 0..ffi::internet_address_list_length(list) {
            let ia = ffi::internet_address_list_get_address(list, i);

            if ffi::g_type_check_instance_is_a(
                ia as *mut ffi::GTypeInstance,
                ffi::internet_address_mailbox_get_type(),
            ) != 0
            {
                let addr = ffi::internet_address_mailbox_get_addr(ia as *mut _);

                if !addr.is_null() {
                    out.push(CStr::from_ptr(addr).to_string_lossy().into_owned());
                }
            } else if ffi::g_type_check_instance_is_a(
                ia as *mut ffi::GTypeInstance,
                ffi::internet_address_group_get_type(),
            ) != 0
            {
                collect(ffi::internet_address_group_get_members(ia as *mut _), out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_to_and_cc() {
        let r =
            Recipients::parse(b"To: a@example.com\r\nCc: B <b@example.com>\r\n\r\nx\r\n").unwrap();
        assert!(r.contains("a@example.com"));
        assert!(r.contains("b@example.com"));
        assert!(!r.contains("c@example.com"));
    }

    #[test]
    fn matches_group_members() {
        let r = Recipients::parse(b"To: g: a@example.com, b@example.com;\r\n\r\n").unwrap();
        assert!(r.contains("b@example.com"));
    }
}
