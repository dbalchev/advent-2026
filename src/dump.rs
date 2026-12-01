
use std::sync;
use std::env;

static IS_DUMP_ENABLED: sync::OnceLock<bool> = sync::OnceLock::new();

pub fn is_dump_enabled() -> bool {
    *IS_DUMP_ENABLED.get_or_init(|| {
        if let Ok(dump_enabled) = env::var("DUMP_ENABLED"){
            dump_enabled == "YES"
        } else {
            false
        }
    })
}

#[macro_export]
macro_rules! dump{
    ($($expr_desc:expr),+) => {
        if $crate::dump::is_dump_enabled() {
            println!(concat!(
                $(stringify!($expr_desc), "={:?} ",)+
            ), $($expr_desc),+);
        }
    }
}
