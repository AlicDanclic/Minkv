//! 基准测试：测量 `set`、`get`、`scan` 操作的吞吐量。
//!
//! 使用 [`criterion`] 框架，运行方式：
//! ```bash
//! cargo bench
//! ```
//!
//! 测试环境：纯内存后端 (`MemoryStorage`)。

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use minkv::{KvStore, MemoryStorage};
use std::time::Duration;

/// 测量 `set` 操作的性能。
fn bench_set(c: &mut Criterion) {
    let mut store = KvStore::new(MemoryStorage::new());
    let mut i = 0u64;
    c.bench_function("set", |b| {
        b.iter(|| {
            i += 1;
            store.set(format!("key{}", i), format!("val{}", i));
        })
    });
}

/// 测量 `get` 操作的性能：预先插入 1000 条数据，然后查询中间键。
fn bench_get(c: &mut Criterion) {
    let mut store = KvStore::new(MemoryStorage::new());
    for i in 0..1000 {
        store.set(format!("k{}", i), format!("v{}", i));
    }
    c.bench_function("get", |b| {
        b.iter(|| {
            black_box(store.get("k500"));
        })
    });
}

/// 测量 `scan` 操作的性能：预先插入 1000 条 `user_*` 数据，扫描前缀。
fn bench_scan(c: &mut Criterion) {
    let mut store = KvStore::new(MemoryStorage::new());
    for i in 0..1000 {
        store.set(format!("user_{}", i), format!("data{}", i));
    }
    c.bench_function("scan", |b| {
        b.iter(|| {
            let items: Vec<_> = store.scan("user_5").collect();
            black_box(items);
        })
    });
}

criterion_group!(
    name = benches;
    config = Criterion::default().measurement_time(Duration::from_secs(10));
    targets = bench_set, bench_get, bench_scan
);
criterion_main!(benches);