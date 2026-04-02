//! The heap allocator.

use crate::config::KERNEL_HEAP_SIZE;

#[alloc_error_handler]
pub fn handle_alloc_error(layout: core::alloc::Layout) -> ! {
    panic!("Heap allocation error, layout = {:?}", layout);
}

static mut HEAP_SPACE: [u8; KERNEL_HEAP_SIZE] = [0; KERNEL_HEAP_SIZE];

pub fn init_heap() {
    unsafe {
        axalloc::global_init(HEAP_SPACE.as_ptr() as usize, KERNEL_HEAP_SIZE);
    }
}

#[allow(unused)]
pub fn heap_test() {
    use alloc::boxed::Box;
    use alloc::vec::Vec;
    use axalloc::{global_allocator, GlobalPage};
    extern "C" {
        fn sbss();
        fn ebss();
    }
    let bss_range = sbss as usize..ebss as usize;
    let a = Box::new(5);
    assert_eq!(*a, 5);
    assert!(bss_range.contains(&(a.as_ref() as *const _ as usize)));
    drop(a);
    let mut v: Vec<usize> = Vec::new();
    for i in 0..500 {
        v.push(i);
    }
    for (i, val) in v.iter().take(500).enumerate() {
        assert_eq!(*val, i);
    }
    assert!(bss_range.contains(&(v.as_ptr() as usize)));
    drop(v);
    let mut page = GlobalPage::alloc_zero().expect("alloc one page by axalloc");
    assert_eq!(page.as_slice()[0], 0);
    page.as_slice_mut()[0] = 0x5a;
    assert_eq!(page.as_slice()[0], 0x5a);
    println!(
        "heap_test passed with {}: used={} avail={}",
        global_allocator().name(),
        global_allocator().used_bytes(),
        global_allocator().available_bytes()
    );
}
