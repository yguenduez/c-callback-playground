use std::sync::OnceLock;
use std::sync::{Arc, Mutex};

type ReactiveCallback = Box<dyn Fn(f32, f32) + Send + Sync>;
static REACTIVE_FN: OnceLock<Arc<Mutex<Option<ReactiveCallback>>>> = OnceLock::new();

extern "C" fn my_callback(a: f32, b: f32) {
    println!("Callback: {}, {}", a, b);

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

// Trick is, that the members are Send+Sync (Arc<Mutex>)
struct Analytics {
    total_calls: Arc<Mutex<u32>>,
    sum_total: Arc<Mutex<f32>>,
}

impl Analytics {
    fn new() -> Self {
        Self {
            total_calls: Arc::new(Mutex::new(0)),
            sum_total: Arc::new(Mutex::new(0.0)),
        }
    }

    fn record(&self, a: f32, b: f32) {
        // The Arc<Mutex> Members make the fn Send+Sync
        let mut calls = self.total_calls.lock().unwrap();
        let mut total = self.sum_total.lock().unwrap();

        *calls += 1;
        *total += a + b;

        println!(
            "Analytics: Call #{}, Sum: {}, Running Total: {}",
            *calls,
            a + b,
            *total
        );
    }

    fn get_stats(&self) -> (u32, f32) {
        let calls = *self.total_calls.lock().unwrap();
        let total = *self.sum_total.lock().unwrap();
        (calls, total)
    }
}

fn main() {
    let analytics = Arc::new(Analytics::new());
    let analytics_clone = analytics.clone();

    set_reactive_handler(move |a, b| {
        analytics_clone.record(a, b);
    });

    my_callback(2.0, 4.0);
    my_callback(1.0, 1.0);
    my_callback(5.0, 3.0);

    let (calls, total) = analytics.get_stats();
    println!("Final stats: {} calls, total sum: {}", calls, total);
}
