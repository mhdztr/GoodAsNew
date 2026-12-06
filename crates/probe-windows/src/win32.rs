#[cfg(target_os = "windows")]
mod imp {
    use std::ffi::c_void;
    use std::io;
    use std::mem::{size_of, zeroed};
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    use std::ptr::{null, null_mut};

    use goodasnew_core::{SmartHealth, decode_nvme_smart_log};

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const RSMB_SIG: u32 = 0x5253_4D42;
    const GENERIC_READ: u32 = 0x8000_0000;
    const FILE_SHARE_READ: u32 = 0x0000_0001;
    const FILE_SHARE_WRITE: u32 = 0x0000_0002;
    const OPEN_EXISTING: u32 = 3;
    const INVALID_HANDLE_VALUE: isize = -1;
    const TOKEN_QUERY: u32 = 0x0008;
    const TOKEN_ELEVATION_CLASS: u32 = 20;
    const IOCTL_STORAGE_QUERY_PROPERTY: u32 = 0x002D_1400;

    #[repr(C)]
    struct MemoryStatusEx {
        dw_length: u32,
        dw_memory_load: u32,
        ull_total_phys: u64,
        ull_avail_phys: u64,
        ull_total_page_file: u64,
        ull_avail_page_file: u64,
        ull_total_virtual: u64,
        ull_avail_virtual: u64,
        ull_avail_extended_virtual: u64,
    }

    #[repr(C)]
    struct SystemPowerStatus {
        ac_line_status: u8,
        battery_flag: u8,
        battery_life_percent: u8,
        system_status_flag: u8,
        battery_life_time: u32,
        battery_full_life_time: u32,
    }

    #[repr(C)]
    struct TokenElevation {
        token_is_elevated: u32,
    }

    #[repr(C)]
    struct StorageProtocolSpecificData {
        protocol_type: u32,
        data_type: u32,
        protocol_data_request_value: u32,
        protocol_data_request_sub_value: u32,
        protocol_data_offset: u32,
        protocol_data_length: u32,
        fixed_protocol_return_data: u32,
        protocol_data_request_sub_value_2: u32,
        protocol_data_request_sub_value_3: u32,
        protocol_data_request_sub_value_4: u32,
    }

    #[repr(C)]
    struct NvmeQueryBuffer {
        property_id: u32,
        query_type: u32,
        protocol_data: StorageProtocolSpecificData,
        log_page: [u8; 512],
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetSystemFirmwareTable(
            firmware_table_provider_signature: u32,
            firmware_table_id: u32,
            p_firmware_table_buffer: *mut u8,
            buffer_size: u32,
        ) -> u32;
        fn GlobalMemoryStatusEx(lp_buffer: *mut MemoryStatusEx) -> i32;
        fn GetSystemPowerStatus(lp_system_power_status: *mut SystemPowerStatus) -> i32;
        fn GetCurrentProcess() -> *mut c_void;
        fn CreateFileW(
            lp_file_name: *const u16,
            dw_desired_access: u32,
            dw_share_mode: u32,
            lp_security_attributes: *const c_void,
            dw_creation_disposition: u32,
            dw_flags_and_attributes: u32,
            h_template_file: *mut c_void,
        ) -> isize;
        fn DeviceIoControl(
            h_device: isize,
            dw_io_control_code: u32,
            lp_in_buffer: *const c_void,
            n_in_buffer_size: u32,
            lp_out_buffer: *mut c_void,
            n_out_buffer_size: u32,
            lp_bytes_returned: *mut u32,
            lp_overlapped: *mut c_void,
        ) -> i32;
        fn CloseHandle(h_object: *mut c_void) -> i32;
    }

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn OpenProcessToken(
            process_handle: *mut c_void,
            desired_access: u32,
            token_handle: *mut *mut c_void,
        ) -> i32;
        fn GetTokenInformation(
            token_handle: *mut c_void,
            token_information_class: u32,
            token_information: *mut c_void,
            token_information_length: u32,
            return_length: *mut u32,
        ) -> i32;
    }

    pub fn is_elevated() -> bool {
        unsafe {
            let mut token: *mut c_void = null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0
                || token.is_null()
            {
                return false;
            }
            let mut elevation = TokenElevation {
                token_is_elevated: 0,
            };
            let mut returned = 0u32;
            let ok = GetTokenInformation(
                token,
                TOKEN_ELEVATION_CLASS,
                (&raw mut elevation).cast::<c_void>(),
                size_of::<TokenElevation>() as u32,
                &mut returned,
            );
            CloseHandle(token);
            ok != 0 && elevation.token_is_elevated != 0
        }
    }

    pub fn read_raw_smbios() -> Option<Vec<u8>> {
        unsafe {
            let size = GetSystemFirmwareTable(RSMB_SIG, 0, null_mut(), 0);
            if size <= 8 {
                return None;
            }
            let mut buf = vec![0u8; size as usize];
            let written = GetSystemFirmwareTable(RSMB_SIG, 0, buf.as_mut_ptr(), size);
            if written <= 8 || written as usize > buf.len() {
                return None;
            }
            // RawSMBIOSData header is 8 bytes: Used20CallingMethod(1), Major(1), Minor(1), DmiRev(1), Length(4)
            Some(buf[8..written as usize].to_vec())
        }
    }

    pub fn read_total_physical_memory() -> Option<u64> {
        unsafe {
            let mut mem: MemoryStatusEx = zeroed();
            mem.dw_length = size_of::<MemoryStatusEx>() as u32;
            if GlobalMemoryStatusEx(&mut mem) != 0 && mem.ull_total_phys > 0 {
                Some(mem.ull_total_phys)
            } else {
                None
            }
        }
    }

    pub fn read_power_status() -> Option<(bool, bool, Option<f32>, String)> {
        unsafe {
            let mut st: SystemPowerStatus = zeroed();
            if GetSystemPowerStatus(&mut st) == 0 {
                return None;
            }
            let ac_connected = st.ac_line_status == 1;
            let battery_present = st.battery_flag != 128 && st.battery_flag != 255;
            let charge_pct =
                (st.battery_life_percent <= 100).then(|| f32::from(st.battery_life_percent));
            let status = if !battery_present {
                "unknown"
            } else if st.battery_flag & 8 != 0 {
                "charging"
            } else if ac_connected && st.battery_life_percent >= 99 {
                "full"
            } else if ac_connected {
                "not_charging"
            } else {
                "discharging"
            };
            Some((
                ac_connected,
                battery_present,
                charge_pct,
                status.to_string(),
            ))
        }
    }

    pub fn read_nvme_smart_physical_drive(drive_index: u32) -> io::Result<SmartHealth> {
        let path = format!("\\\\.\\PhysicalDrive{drive_index}");
        let wide: Vec<u16> = std::ffi::OsStr::new(&path)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        let handle = unsafe {
            CreateFileW(
                wide.as_ptr(),
                GENERIC_READ,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                null(),
                OPEN_EXISTING,
                0,
                null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }

        let res = query_nvme_smart_with_property_id(handle, 49) // StorageDeviceProtocolSpecificProperty
            .or_else(|_| query_nvme_smart_with_property_id(handle, 50)); // StorageAdapterProtocolSpecificProperty

        unsafe {
            CloseHandle(handle as *mut c_void);
        }
        res
    }

    fn query_nvme_smart_with_property_id(
        handle: isize,
        property_id: u32,
    ) -> io::Result<SmartHealth> {
        let mut buf: NvmeQueryBuffer = unsafe { zeroed() };
        buf.property_id = property_id;
        buf.query_type = 0; // PropertyStandardQuery
        buf.protocol_data = StorageProtocolSpecificData {
            protocol_type: 3,               // ProtocolTypeNvme
            data_type: 2,                   // NVMeDataTypeLogPage
            protocol_data_request_value: 2, // LID 0x02 SMART/Health
            protocol_data_request_sub_value: 0,
            protocol_data_offset: size_of::<StorageProtocolSpecificData>() as u32,
            protocol_data_length: 512,
            fixed_protocol_return_data: 0,
            protocol_data_request_sub_value_2: 0,
            protocol_data_request_sub_value_3: 0,
            protocol_data_request_sub_value_4: 0,
        };

        let buf_size = size_of::<NvmeQueryBuffer>() as u32;
        let mut returned = 0u32;
        let ok = unsafe {
            DeviceIoControl(
                handle,
                IOCTL_STORAGE_QUERY_PROPERTY,
                (&raw const buf).cast::<c_void>(),
                buf_size,
                (&raw mut buf).cast::<c_void>(),
                buf_size,
                &mut returned,
                null_mut(),
            )
        };

        if ok == 0 {
            return Err(io::Error::last_os_error());
        }

        Ok(decode_nvme_smart_log(&buf.log_page))
    }

    pub fn run_hidden_powershell(script: &str) -> Option<String> {
        let output = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                script,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;

        if !output.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
        (!text.is_empty()).then_some(text)
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    use std::io;

    use goodasnew_core::SmartHealth;

    pub fn is_elevated() -> bool {
        false
    }

    pub fn read_raw_smbios() -> Option<Vec<u8>> {
        None
    }

    pub fn read_total_physical_memory() -> Option<u64> {
        None
    }

    pub fn read_power_status() -> Option<(bool, bool, Option<f32>, String)> {
        None
    }

    pub fn read_nvme_smart_physical_drive(_drive_index: u32) -> io::Result<SmartHealth> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Windows IOCTL only available on Windows",
        ))
    }

    pub fn run_hidden_powershell(_script: &str) -> Option<String> {
        None
    }
}

pub use imp::{
    is_elevated, read_nvme_smart_physical_drive, read_power_status, read_raw_smbios,
    read_total_physical_memory, run_hidden_powershell,
};
