use std::sync::OnceLock;
use std::sync::{Arc, Mutex};

type ReactiveCallback = Box<dyn Fn(f32, f32) + Send + Sync>;
static REACTIVE_FN: OnceLock<Arc<Mutex<Option<ReactiveCallback>>>> = OnceLock::new();

extern "C" fn my_callback(a: f32, b: f32) {
    println!("Callback: {}, {}", a, b);

    // Reactively call the registered function
    if let Some(reactive) = REACTIVE_FN.get() {
        if let Ok(guard) = reactive.lock() {
            if let Some(ref func) = *guard {
                func(a, b);
            }
        }
    }
}

fn set_reactive_handler<F>(handler: F)
where
    F: Fn(f32, f32) + Send + Sync + 'static,
{
    let reactive = REACTIVE_FN.get_or_init(|| Arc::new(Mutex::new(None)));
    *reactive.lock().unwrap() = Some(Box::new(handler));
}

fn main() {
    set_reactive_handler(|a, b| {
        println!("REACTIVE: Immediately got {} and {}!", a, b);
        if a + b > 5.0 {
            println!("Sum is high!");
        }
    });

    my_callback(2.0, 4.0);
    my_callback(1.0, 1.0);
}
