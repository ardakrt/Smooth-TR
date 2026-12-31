## Summary / Özet

<!-- Describe what this pull request changes and why. / Bu PR'ın neyi neden değiştirdiğini kısaca açıklayın. -->

## Type of Change / Değişiklik Türü

- [ ] Bug fix / Hata düzeltmesi
- [ ] Smooth-TR feature / Smooth-TR özelliği
- [ ] Turkish localization or docs / Türkçe çeviri veya dokümantasyon
- [ ] Performance or reliability / Performans veya kararlılık iyileştirmesi
- [ ] CI / build / maintenance / Altyapı veya bakım

## Upstream Attribution & Scope / Upstream İlişkisi

- [ ] Does this touch upstream core/platform code? If yes, keep diffs minimal and cleanly separated so upstream syncs stay manageable.
- [ ] Preserves GPL-3.0-only license headers and upstream attribution.

## Verification Checklist / Doğrulama Listesi

- [ ] `cargo fmt --all --check` passes
- [ ] `cargo clippy --workspace --all-targets --locked` passes with zero warnings
- [ ] `cargo test --workspace --locked` passes
- [ ] New or changed core logic includes unit/regression tests
- [ ] Any new UI strings added via `tr("...")` are translated in both `crates/core/src/tr.txt` and `crates/core/src/pl.txt` with matching placeholders
- [ ] Tested on Windows 11 (include `--try` or `--render` screenshots for visual changes)
- [ ] No unnecessary background polling or idle CPU regression introduced
