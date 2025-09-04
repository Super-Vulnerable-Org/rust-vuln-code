use std::ptr;

fn main() {
    let mut data = vec![1, 2, 3, 4, 5];

    unsafe {
        // ❌ Creating two mutable references to the same vector at once (undefined behavior)
        let ptr1: *mut i32 = data.as_mut_ptr();
        let ptr2: *mut i32 = data.as_mut_ptr().add(1);

        // Mutating through raw pointers unsafely
        *ptr1 = 42;
        *ptr2 = 99;
    }

    println!("{:?}", data);

    unsafe {
        // ❌ Dangling pointer: freeing memory manually and then accessing it
        let raw = Box::into_raw(Box::new(10));
        Box::from_raw(raw); // memory freed here

        // Use-after-free (undefined behavior!)
        println!("Dangling value: {}", *raw);
    }
}
