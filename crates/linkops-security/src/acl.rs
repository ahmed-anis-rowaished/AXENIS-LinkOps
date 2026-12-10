use super::SecurityError;
use std::{
    ffi::c_void,
    os::windows::{ffi::OsStrExt, fs::MetadataExt},
    path::Path,
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, LocalFree},
    Security::{
        AclSizeInformation,
        Authorization::{
            ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
            ConvertStringSidToSidW, GetNamedSecurityInfoW, SetNamedSecurityInfoW, SE_FILE_OBJECT,
        },
        EqualSid, GetAce, GetAclInformation, GetSecurityDescriptorControl,
        GetSecurityDescriptorDacl, GetTokenInformation, TokenUser, ACCESS_ALLOWED_ACE, ACE_HEADER,
        ACL, ACL_SIZE_INFORMATION, DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION,
        PROTECTED_DACL_SECURITY_INFORMATION, SE_DACL_PROTECTED, TOKEN_QUERY, TOKEN_USER,
    },
    Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT,
    System::Threading::{GetCurrentProcess, OpenProcessToken},
};

fn wide(value: &std::ffi::OsStr) -> Vec<u16> {
    value.encode_wide().chain(std::iter::once(0)).collect()
}
fn sid_string() -> Result<String, SecurityError> {
    let mut token = std::ptr::null_mut();
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
        return Err(SecurityError::Unavailable);
    }
    let result = (|| {
        let mut needed = 0;
        unsafe {
            GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut needed);
        }
        if needed == 0 || needed > 4096 {
            return Err(SecurityError::Unavailable);
        }
        let mut buffer = vec![0usize; (needed as usize).div_ceil(std::mem::size_of::<usize>())];
        if unsafe {
            GetTokenInformation(
                token,
                TokenUser,
                buffer.as_mut_ptr() as *mut c_void,
                needed,
                &mut needed,
            )
        } == 0
        {
            return Err(SecurityError::Unavailable);
        }
        let user = unsafe { &*(buffer.as_ptr() as *const TOKEN_USER) };
        let mut value = std::ptr::null_mut();
        if unsafe { ConvertSidToStringSidW(user.User.Sid, &mut value) } == 0 {
            return Err(SecurityError::Unavailable);
        }
        let length = unsafe { (0..512).position(|i| *value.add(i) == 0) }
            .ok_or(SecurityError::Unavailable)?;
        let sid = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(value, length) });
        unsafe {
            LocalFree(value as *mut c_void);
        }
        Ok(sid)
    })();
    unsafe {
        CloseHandle(token);
    }
    result
}
pub fn current_user_sid() -> Result<String, SecurityError> {
    sid_string()
}

fn reject_reparse(path: &Path) -> Result<(), SecurityError> {
    if path.to_string_lossy().starts_with("\\\\") {
        return Err(SecurityError::Permissions);
    }
    for ancestor in path.ancestors() {
        if let Ok(metadata) = std::fs::symlink_metadata(ancestor) {
            if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
                return Err(SecurityError::Permissions);
            }
        }
    }
    Ok(())
}

fn new_acl(path: &Path) -> Result<(), SecurityError> {
    let sid = sid_string()?;
    let sddl = if path.is_dir() {
        format!("D:P(A;OICI;FA;;;{})", sid)
    } else {
        format!("D:P(A;;FA;;;{})", sid)
    };
    let mut descriptor = std::ptr::null_mut();
    if unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            wide(std::ffi::OsStr::new(&sddl)).as_ptr(),
            1,
            &mut descriptor,
            std::ptr::null_mut(),
        )
    } == 0
    {
        return Err(SecurityError::Permissions);
    }
    let result = (|| {
        let mut present = 0;
        let mut defaulted = 0;
        let mut dacl = std::ptr::null_mut();
        if unsafe { GetSecurityDescriptorDacl(descriptor, &mut present, &mut dacl, &mut defaulted) }
            == 0
            || present == 0
            || dacl.is_null()
        {
            return Err(SecurityError::Permissions);
        }
        let error = unsafe {
            SetNamedSecurityInfoW(
                wide(path.as_os_str()).as_ptr() as *mut u16,
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                dacl,
                std::ptr::null(),
            )
        };
        if error != 0 {
            return Err(SecurityError::Permissions);
        }
        Ok(())
    })();
    unsafe {
        LocalFree(descriptor);
    }
    result?;
    verify_file(path)
}

pub fn protect_directory(path: &Path) -> Result<(), SecurityError> {
    reject_reparse(path)?;
    if path.exists() {
        return verify_file(path);
    }
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            protect_directory(parent)?;
        }
    }
    std::fs::create_dir(path)?;
    new_acl(path)
}
pub fn protect_file(path: &Path) -> Result<(), SecurityError> {
    reject_reparse(path)?;
    if !path.exists() {
        return Err(SecurityError::Missing);
    }
    new_acl(path)
}

pub fn verify_file(path: &Path) -> Result<(), SecurityError> {
    reject_reparse(path)?;
    if !path.exists() {
        return Err(SecurityError::Missing);
    }
    let mut owner = std::ptr::null_mut();
    let mut dacl: *mut ACL = std::ptr::null_mut();
    let mut descriptor = std::ptr::null_mut();
    let error = unsafe {
        GetNamedSecurityInfoW(
            wide(path.as_os_str()).as_ptr(),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            &mut owner,
            std::ptr::null_mut(),
            &mut dacl,
            std::ptr::null_mut(),
            &mut descriptor,
        )
    };
    if error != 0 {
        return Err(SecurityError::Permissions);
    }
    let result = (|| {
        if owner.is_null() || dacl.is_null() {
            return Err(SecurityError::Permissions);
        }
        let mut control = 0;
        let mut revision = 0;
        if unsafe { GetSecurityDescriptorControl(descriptor, &mut control, &mut revision) } == 0
            || control & SE_DACL_PROTECTED == 0
        {
            return Err(SecurityError::Permissions);
        }
        let sid = sid_string()?;
        let mut user_sid = std::ptr::null_mut();
        if unsafe {
            ConvertStringSidToSidW(wide(std::ffi::OsStr::new(&sid)).as_ptr(), &mut user_sid)
        } == 0
        {
            return Err(SecurityError::Permissions);
        }
        let check = (|| {
            if unsafe { EqualSid(owner, user_sid) } == 0 {
                return Err(SecurityError::Permissions);
            }
            let mut info = ACL_SIZE_INFORMATION {
                AceCount: 0,
                AclBytesInUse: 0,
                AclBytesFree: 0,
            };
            if unsafe {
                GetAclInformation(
                    dacl,
                    &mut info as *mut _ as *mut c_void,
                    std::mem::size_of_val(&info) as u32,
                    AclSizeInformation,
                )
            } == 0
                || info.AceCount != 1
            {
                return Err(SecurityError::Permissions);
            }
            let mut ace = std::ptr::null_mut();
            if unsafe { GetAce(dacl, 0, &mut ace) } == 0 {
                return Err(SecurityError::Permissions);
            }
            let header = unsafe { &*(ace as *const ACE_HEADER) };
            if header.AceType != 0 {
                return Err(SecurityError::Permissions);
            }
            let allowed = unsafe { &*(ace as *const ACCESS_ALLOWED_ACE) };
            let ace_sid = &allowed.SidStart as *const u32 as *mut c_void;
            if unsafe { EqualSid(ace_sid, user_sid) } == 0 {
                return Err(SecurityError::Permissions);
            }
            Ok(())
        })();
        unsafe {
            LocalFree(user_sid);
        }
        check
    })();
    unsafe {
        LocalFree(descriptor);
    }
    result
}
