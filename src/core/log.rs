use chrono::Utc;

pub fn log(module: &str, event: &str, trace_id: &str) {
    let time = Utc::now().format("%Y-%m-%d %H:%M:%S");

    println!(
        "[{}] [{}] {} trace={}",
        time,
        module,
        event,
        trace_id
    );
}