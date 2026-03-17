load("@bazel_tools//tools/build_defs/repo:http.bzl", "http_archive")

http_archive(
    name = "rules_rust",
    sha256 = "6f3b48c7c54b2b8c1c80b91c2f3c3c3a7a3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c",
    strip_prefix = "rules_rust-0.56.0",
    urls = [
        "https://github.com/bazelbuild/rules_rust/releases/download/0.56.0/rules_rust-0.56.0.tar.gz",
    ],
)

load("@rules_rust//rust:repositories.bzl", "rules_rust_dependencies", "rust_register_toolchains")

rules_rust_dependencies()

rust_register_toolchains(
    versions = ["1.81.0"],
)

load("@rules_rust//crate_universe:repositories.bzl", "crate_universe_dependencies")

crate_universe_dependencies()

load("@rules_rust//crate_universe:defs.bzl", "crate", "crates_repository")

crates_repository(
    name = "crates_io",
    annotations = {
        "serde": [crate.annotation(
            rustc_flags = ["--cfg", "ops"],
        )],
    },
    cargo_lockfile = "//:Cargo.lock",
    isolated = True,
    lockfile = "//:Cargo.Bazel.lock",
    packages = {
        "tokio": crate.spec(
            version = "1",
            features = ["macros", "rt-multi-thread", "time", "sync", "fs", "process", "io-util", "net", "signal", "tracing"],
        ),
        "tokio-stream": crate.spec(version = "0.1"),
        "reqwest": crate.spec(
            version = "0.13",
            features = ["cookies", "json", "gzip", "brotli", "deflate", "zstd", "stream", "http2", "query"],
        ),
        "scraper": crate.spec(version = "0.22"),
        "regex": crate.spec(version = "1"),
        "serde": crate.spec(
            version = "1",
            features = ["derive", "rc"],
        ),
        "serde_json": crate.spec(version = "1"),
        "url": crate.spec(version = "2"),
        "hashbrown": crate.spec(
            version = "0.16",
            features = ["serde"],
        ),
        "log": crate.spec(version = "0.4"),
        "lazy_static": crate.spec(version = "1"),
        "ahash": crate.spec(
            version = "0.8",
            features = ["std"],
        ),
        "smallvec": crate.spec(
            version = "1",
            features = ["serde"],
        ),
        "num_cpus": crate.spec(version = "1"),
        "bytes": crate.spec(
            version = "1",
            features = ["serde"],
        ),
        "percent-encoding": crate.spec(version = "2"),
        "lol_html": crate.spec(version = "2"),
        "strum": crate.spec(
            version = "0.27",
            features = ["derive"],
        ),
        "case_insensitive_string": crate.spec(
            version = "0.2",
            features = ["compact", "serde"],
        ),
        "string_concat": crate.spec(version = "0.0.1"),
        "phf": crate.spec(version = "0.11"),
        "auto_encoder": crate.spec(version = "0.1"),
        "aho-corasick": crate.spec(version = "1"),
        "h2": crate.spec(version = "0.4"),
        "tower": crate.spec(
            version = "0.5",
            features = ["limit"],
        ),
        "pin-project-lite": crate.spec(version = "0.2"),
        "env_logger": crate.spec(version = "0.11"),
        "llm_models_spider": crate.spec(version = "0.1.9"),
        "quick-xml": crate.spec(
            version = "0.39",
            features = ["serde", "serialize", "async-tokio"],
        ),
    },
)
