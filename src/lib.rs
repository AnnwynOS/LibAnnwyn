#![no_std]

pub const SYS_LOG: u64 = 0;
pub const SYS_YIELD: u64 = 1;
pub const SYS_EXIT: u64 = 2;
pub const SYS_IPC_SEND: u64 = 3;
pub const SYS_IPC_RECV: u64 = 4;
pub const SYS_CAP_REVOKE: u64 = 6;
pub const SYS_MEM_MAP: u64 = 7;
pub const SYS_ENDPOINT_CREATE: u64 = 8;
pub const SYS_EXEC: u64 = 9;
pub const SYS_IPC_RECV_BLOCK: u64 = 10;

/// Syscall 0 argument
#[inline(always)]
pub unsafe fn syscall0(nr: u64) -> i64 {
    let ret: i64;
    unsafe {
        core::arch::asm!(
        "syscall",
        in("rax") nr,
        lateout("rax") ret,
        // SYSCALL écrase rcx et r11
        lateout("rcx") _,
        lateout("r11") _,
        options(nostack),
        );
    }

    ret
}

/// Syscall avec 1 argument
#[inline(always)]
pub unsafe fn syscall1(nr: u64, a1: u64) -> i64 {
    let ret: i64;

    unsafe {
        core::arch::asm!(
        "syscall",
        in("rax") nr,
        in("rdi") a1,
        lateout("rax") ret,
        lateout("rcx") _,
        lateout("r11") _,
        options(nostack),
        );
    }

    ret
}

/// Syscall avec 2 arguments
#[inline(always)]
pub unsafe fn syscall2(nr: u64, a1: u64, a2: u64) -> i64 {
    let ret: i64;

    unsafe {
        core::arch::asm!(
        "syscall",
        in("rax") nr,
        in("rdi") a1,
        in("rsi") a2,
        lateout("rax") ret,
        lateout("rcx") _,
        lateout("r11") _,
        options(nostack),
        );
    }

    ret
}

/// Syscall avec 3 arguments
#[inline(always)]
pub unsafe fn syscall3(nr: u64, a1: u64, a2: u64, a3: u64) -> i64 {
    let ret: i64;
    unsafe {
        core::arch::asm!(
        "syscall",
        in("rax") nr,
        in("rdi") a1,
        in("rsi") a2,
        in("rdx") a3,
        lateout("rax") ret,
        lateout("rcx") _,
        lateout("r11") _,
        options(nostack),
        );
    }

    ret
}

/// Syscall avec 4 arguments
#[inline(always)]
pub unsafe fn syscall4(nr: u64, a1: u64, a2: u64, a3: u64, a4: u64) -> i64 {
    let ret: i64;
    unsafe {
        core::arch::asm!(
        "syscall",
        in("rax") nr,
        in("rdi") a1,
        in("rsi") a2,
        in("rdx") a3,
        in("r10") a4,
        lateout("rax") ret,
        lateout("rcx") _,
        lateout("r11") _,
        options(nostack),
        );
    }
    ret
}

pub fn log(msg: &str) -> i64 {
    unsafe {
        syscall2(SYS_LOG, msg.as_ptr() as u64, msg.len() as u64)
    }
}

#[inline]
pub fn yield_now() {
    unsafe { syscall0(SYS_YIELD); }
}

pub fn exit(code: i32) -> ! {
    unsafe { syscall1(SYS_EXIT, code as u64); }
    loop { unsafe { core::arch::asm!("hlt", options(nostack, nomem)); } }
}

pub fn endpoint_create() -> i64 {
    unsafe { syscall1(SYS_ENDPOINT_CREATE, 0) }
}

pub fn ipc_send(cap_id: u64, endpoint_id: u64, data: &[u8]) -> i64 {
    let ptr = if data.is_empty() { 0 } else { data.as_ptr() as u64 };
    unsafe { syscall3(SYS_IPC_SEND, cap_id, endpoint_id, ptr) }
}

pub fn ipc_recv(cap_id: u64, endpoint_id: u64, buf: &mut [u8]) -> i64 {
    let mut received_len: u32 = 0;
    let ret = unsafe {
        syscall4(
            SYS_IPC_RECV,
            cap_id,
            endpoint_id,
            buf.len() as u64,
            &mut received_len as *mut u32 as u64,
        )
    };
    ret
}

pub fn cap_revoke(cap_id: u64) -> i64 {
    unsafe { syscall1(SYS_CAP_REVOKE, cap_id) }
}


#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    // En userspace : logguer et exit avec code d'erreur
    log("PANIC");
    exit(1)
}

pub fn ipc_recv_blocking(cap_id: u64, endpoint_id: u64, buf: &mut [u8]) -> i64 {
    unsafe {
        syscall4(
            SYS_IPC_RECV_BLOCK,
            cap_id,
            endpoint_id,
            buf.as_mut_ptr() as u64,
            buf.len() as u64,
        )
    }
}