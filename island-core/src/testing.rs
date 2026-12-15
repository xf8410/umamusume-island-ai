//! 测试支持：仓根统一测试数据根定位与种子工具。

use std::path::PathBuf;

/// 返回仓根下的 `data` 目录（测试用）。
pub fn data_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."))
        .join("data")
}

/// 返回仓根下的 `tests` 目录（测试用）。
pub fn tests_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."))
        .join("tests")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roots_are_absolute_or_relative_paths() {
        let _ = data_root();
        let _ = tests_root();
    }
}
