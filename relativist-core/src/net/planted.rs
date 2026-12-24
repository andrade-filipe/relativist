use tokio::sync::mpsc;
pub(crate) use futures::Stream;
fn a() { futures::executor::block_on(f()); }
fn b() { println!("x"); }
fn c() { dbg!(1); }
