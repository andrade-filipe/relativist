pub fn a() { tokio::time::interval(D); }
pub fn b() { f().await; }
pub fn c() { spawn(async move { 1 }); }
