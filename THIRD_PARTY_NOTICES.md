# 第三方开源组件声明

本文件列出翻翻相册 Flipix 1.0.0 的源码与发布包所使用的第三方开源组件，版权归各组件作者所有。许可证全文见 [`licenses/`](./licenses/)。

清单由 `Cargo.lock`（Windows x64 目标）与随程序分发的字体、图标生成：共 251 个 Rust 组件（其中 16 个仅在编译期使用，不随程序分发）、2 款字体、1 套图标。

## Rust 组件（235）

| 组件 | 版本 | 许可证（SPDX） | 版权持有者 | 源码 |
|---|---|---|---|---|
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | Copyright (C) Jonas Schievink <jonasschievink@gmail.com> | https://github.com/oyvindln/adler2 |
| aho-corasick | 1.1.5 | Unlicense OR MIT | Copyright (c) 2015 Andrew Gallant | https://github.com/BurntSushi/aho-corasick |
| alloc-no-stdlib | 3.0.0 | BSD-3-Clause | Copyright (c) 2016 Dropbox, Inc. | https://github.com/dropbox/rust-alloc-no-stdlib |
| alloc-stdlib | 0.3.0 | BSD-3-Clause | Copyright (c) Daniel Reiter Horn | https://github.com/dropbox/rust-alloc-no-stdlib |
| anyhow | 1.0.104 | MIT OR Apache-2.0 | Copyright (c) David Tolnay | https://github.com/dtolnay/anyhow |
| base64 | 0.23.1 | MIT OR Apache-2.0 | Copyright (c) 2025 Alice Maz, Marshall Pierce | https://github.com/marshallpierce/rust-base64 |
| bit-set | 0.8.0 | Apache-2.0 OR MIT | Copyright (c) 2023 The Rust Project Developers | https://github.com/contain-rs/bit-set |
| bit-vec | 0.8.0 | Apache-2.0 OR MIT | Copyright (c) 2023 The Rust Project Developers | https://github.com/contain-rs/bit-vec |
| bitflags | 1.3.2 | MIT OR Apache-2.0 | Copyright (c) 2014 The Rust Project Developers | https://github.com/bitflags/bitflags |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | Copyright (c) 2014 The Rust Project Developers | https://github.com/bitflags/bitflags |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | Copyright (c) 2018-2019 The RustCrypto Project Developers | https://github.com/RustCrypto/utils |
| brotli | 9.1.1 | BSD-3-Clause AND MIT | Copyright (c) 2016 Dropbox, Inc.；Copyright (c) 2009, 2010, 2013-2016 by the Brotli Authors. | https://github.com/dropbox/rust-brotli |
| brotli-decompressor | 6.2.0 | BSD-3-Clause OR MIT | Copyright (c) 2016 Dropbox, Inc. | https://github.com/dropbox/rust-brotli-decompressor |
| bs58 | 0.5.1 | MIT OR Apache-2.0 | Copyright (c) 2016 The roaring-rs developers. | https://github.com/Nullus157/bs58-rs |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | Copyright (c) 2019 Daniel "Lokathor" Gee. | https://github.com/Lokathor/bytemuck |
| byteorder | 1.5.0 | Unlicense OR MIT | Copyright (c) 2015 Andrew Gallant | https://github.com/BurntSushi/byteorder |
| byteorder-lite | 0.1.0 | Unlicense OR MIT | Copyright (c) 2015 Andrew Gallant | https://github.com/image-rs/byteorder-lite |
| bytes | 1.12.1 | MIT | Copyright (c) 2018 Carl Lerche | https://github.com/tokio-rs/bytes |
| camino | 1.2.6 | MIT OR Apache-2.0 | Copyright (c) Without Boats；Copyright (c) Ashley Williams 等 4 项 | https://github.com/camino-rs/camino |
| cargo-platform | 0.1.9 | MIT OR Apache-2.0 | Copyright (c) the cargo authors | https://github.com/rust-lang/cargo |
| cargo_metadata | 0.19.2 | MIT | Copyright (c) Oliver Schneider | https://github.com/oli-obk/cargo_metadata |
| cfb | 0.14.0 | MIT | Copyright (c) 2017 Matthew D. Steele | https://github.com/mdsteele/rust-cfb |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | Copyright (c) 2014 Alex Crichton | https://github.com/rust-lang/cfg-if |
| chrono | 0.4.45 | MIT OR Apache-2.0 | Copyright (c) 2014, Kang Seonghoon. | https://github.com/chronotope/chrono |
| cookie | 0.18.2 | MIT OR Apache-2.0 | Copyright 2017 Sergio Benitez；Copyright 2014 Alex Chricton 等 4 项 | https://github.com/SergioBenitez/cookie-rs |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | Copyright (c) 2020-2025 The RustCrypto Project Developers | https://github.com/RustCrypto/utils |
| crc32fast | 1.5.4 | MIT OR Apache-2.0 | Copyright (c) 2018 Sam Rijs, Alex Crichton and contributors | https://github.com/srijs/rust-crc32fast |
| crossbeam-channel | 0.5.17 | MIT OR Apache-2.0 | Copyright (c) 2019 The Crossbeam Project Developers；Copyright (c) 2009 The Go Authors. All rights reserved. | https://github.com/crossbeam-rs/crossbeam |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 | Copyright (c) 2019 The Crossbeam Project Developers | https://github.com/crossbeam-rs/crossbeam |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | Copyright (c) 2021 RustCrypto Developers | https://github.com/RustCrypto/traits |
| cssparser | 0.37.0 | MPL-2.0 | Copyright (c) Simon Sapin | https://github.com/servo/rust-cssparser |
| cssparser-macros | 0.7.1 | MPL-2.0 | Copyright (c) Simon Sapin | https://github.com/servo/rust-cssparser |
| ctor | 1.0.13 | Apache-2.0 OR MIT | Copyright (c) Matt Mastracci | https://github.com/mmastrac/linktime |
| darling | 0.24.1 | MIT | Copyright (c) 2017 Ted Driggs | https://github.com/TedDriggs/darling |
| darling_core | 0.24.1 | MIT | Copyright (c) 2017 Ted Driggs | https://github.com/TedDriggs/darling |
| darling_macro | 0.24.1 | MIT | Copyright (c) 2017 Ted Driggs | https://github.com/TedDriggs/darling |
| defmt | 1.2.0 | MIT OR Apache-2.0 | Copyright (c) Ferrous Systems | https://github.com/knurling-rs/defmt |
| defmt-macros | 1.2.0 | MIT OR Apache-2.0 | Copyright (c) Ferrous Systems | https://github.com/knurling-rs/defmt |
| defmt-parser | 1.1.0 | MIT OR Apache-2.0 | Copyright (c) Ferrous Systems | https://github.com/knurling-rs/defmt |
| deranged | 0.5.9 | MIT OR Apache-2.0 | Copyright 2024 Jacob Pratt et al.；Copyright (c) 2024 Jacob Pratt et al. | https://github.com/jhpratt/deranged |
| derive_more | 2.1.1 | MIT | Copyright (c) 2016 Jelte Fennema | https://github.com/JelteF/derive_more |
| derive_more-impl | 2.1.1 | MIT | Copyright (c) 2016 Jelte Fennema | https://github.com/JelteF/derive_more |
| digest | 0.10.7 | MIT OR Apache-2.0 | Copyright (c) 2017 Artyom Pavlov | https://github.com/RustCrypto/traits |
| dirs | 7.0.0 | MIT OR Apache-2.0 | Copyright (c) 2018-2019 dirs-rs contributors | https://codeberg.org/dirs/dirs-rs |
| dirs-sys | 0.5.0 | MIT OR Apache-2.0 | Copyright (c) 2018-2019 dirs-rs contributors | https://github.com/dirs-dev/dirs-sys-rs |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 | Copyright (c) Jane Lusby | https://github.com/yaahc/displaydoc |
| dom_query | 0.28.0 | MIT | Copyright (c) 2023 Mykola Humanov | https://github.com/niklak/dom_query |
| dpi | 0.1.2 | Apache-2.0 AND MIT | Copyright (c) 2018 Jorge Aparicio；Copyright © 2005-2020 Rich Felker, et al. 等 8 项 | https://github.com/rust-windowing/winit |
| dtoa | 1.0.11 | MIT OR Apache-2.0 | Copyright (c) David Tolnay | https://github.com/dtolnay/dtoa |
| dtoa-short | 0.3.5 | MPL-2.0 | Copyright (c) Xidorn Quan | https://github.com/upsuper/dtoa-short |
| dunce | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 | Copyright (c) Kornel | https://gitlab.com/kornelski/dunce |
| dyn-clone | 1.0.20 | MIT OR Apache-2.0 | Copyright (c) David Tolnay | https://github.com/dtolnay/dyn-clone |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | Copyright (c) 2016--2023 | https://github.com/indexmap-rs/equivalent |
| erased-serde | 0.4.11 | MIT OR Apache-2.0 | Copyright (c) David Tolnay | https://github.com/dtolnay/erased-serde |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | Copyright (c) Stjepan Glavina | https://github.com/smol-rs/fastrand |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | Copyright (c) The image-rs Developers | https://github.com/image-rs/fdeflate |
| flate2 | 1.1.10 | MIT OR Apache-2.0 | Copyright (c) 2014-2026 Alex Crichton | https://github.com/rust-lang/flate2-rs |
| fnv | 1.0.7 | Apache-2.0 OR MIT | Copyright (c) 2017 Contributors | https://github.com/servo/rust-fnv |
| foldhash | 0.2.0 | Zlib | Copyright (c) 2024 Orson Peters | https://github.com/orlp/foldhash |
| form_urlencoded | 1.2.2 | MIT OR Apache-2.0 | Copyright (c) 2013-2016 The rust-url developers | https://github.com/servo/rust-url |
| generic-array | 0.14.7 | MIT | Copyright (c) 2015 Bartłomiej Kamiński | https://github.com/fizyk20/generic-array |
| getrandom | 0.3.4 | MIT OR Apache-2.0 | Copyright (c) 2018-2025 The rust-random Project Developers；Copyright (c) 2014 The Rust Project Developers | https://github.com/rust-random/getrandom |
| getrandom | 0.4.3 | MIT OR Apache-2.0 | Copyright (c) 2018-2026 The rust-random Project Developers；Copyright (c) 2014 The Rust Project Developers | https://github.com/rust-random/getrandom |
| glob | 0.3.4 | MIT OR Apache-2.0 | Copyright (c) 2014 The Rust Project Developers | https://github.com/rust-lang/glob |
| hashbrown | 0.12.3 | MIT OR Apache-2.0 | Copyright (c) 2016 Amanieu d'Antras | https://github.com/rust-lang/hashbrown |
| hashbrown | 0.17.1 | MIT OR Apache-2.0 | Copyright (c) 2016 Amanieu d'Antras | https://github.com/rust-lang/hashbrown |
| heck | 0.5.0 | MIT OR Apache-2.0 | Copyright (c) 2015 The Rust Project Developers | https://github.com/withoutboats/heck |
| hex | 0.4.3 | MIT OR Apache-2.0 | Copyright (c) 2013-2014 The Rust Project Developers.；Copyright (c) 2015-2020 The rust-hex Developers | https://github.com/KokaKiwi/rust-hex |
| html5ever | 0.39.0 | MIT OR Apache-2.0 | Copyright (c) 2014 The html5ever Project Developers | https://github.com/servo/html5ever |
| http | 1.5.0 | MIT OR Apache-2.0 | Copyright 2017 http-rs authors；Copyright (c) 2017 http-rs authors | https://github.com/hyperium/http |
| http-range | 0.1.6 | MIT | Copyright (c) 2016 Luka Zakrajšek | https://github.com/bancek/rust-http-range |
| ico | 0.6.0 | MIT | Copyright (c) 2018 Matthew D. Steele | https://github.com/mdsteele/rust-ico |
| icu_collections | 2.4.0 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. | https://github.com/unicode-org/icu4x |
| icu_locale_core | 2.4.0 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. | https://github.com/unicode-org/icu4x |
| icu_normalizer | 2.4.0 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. | https://github.com/unicode-org/icu4x |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. | https://github.com/unicode-org/icu4x |
| icu_properties | 2.4.0 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. | https://github.com/unicode-org/icu4x |
| icu_properties_data | 2.4.0 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. | https://github.com/unicode-org/icu4x |
| icu_provider | 2.4.0 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. | https://github.com/unicode-org/icu4x |
| ident_case | 1.0.1 | MIT OR Apache-2.0 | Copyright (c) Ted Driggs | https://github.com/TedDriggs/ident_case |
| idna | 1.1.0 | MIT OR Apache-2.0 | Copyright (c) 2013-2025 The rust-url developers | https://github.com/servo/rust-url/ |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT | Copyright (c) The rust-url developers | https://github.com/hsivonen/idna_adapter |
| image | 0.25.10 | MIT OR Apache-2.0 | Copyright (c) The image-rs Developers | https://github.com/image-rs/image |
| indexmap | 1.9.3 | Apache-2.0 OR MIT | Copyright (c) 2016--2017 | https://github.com/bluss/indexmap |
| indexmap | 2.14.2 | Apache-2.0 OR MIT | Copyright (c) 2016--2017 | https://github.com/indexmap-rs/indexmap |
| infer | 0.22.0 | MIT | Copyright (c) 2019 Bojan | https://github.com/bojand/infer |
| itoa | 1.0.18 | MIT OR Apache-2.0 | Copyright (c) David Tolnay | https://github.com/dtolnay/itoa |
| jiff | 0.2.38 | Unlicense OR MIT | Copyright (c) 2015 Andrew Gallant | https://github.com/BurntSushi/jiff |
| jiff-core | 0.1.1 | Unlicense OR MIT | Copyright (c) 2015 Andrew Gallant | https://github.com/BurntSushi/jiff |
| jiff-tzdb | 0.1.9 | Unlicense OR MIT | Copyright (c) 2015 Andrew Gallant | https://github.com/BurntSushi/jiff |
| jiff-tzdb-platform | 0.1.3 | Unlicense OR MIT | Copyright (c) 2015 Andrew Gallant | https://github.com/BurntSushi/jiff |
| json-patch | 4.2.0 | MIT OR Apache-2.0 | Copyright (c) 2017 Ivan Dubrov | https://github.com/idubrov/json-patch |
| jsonptr | 0.7.1 | MIT OR Apache-2.0 | Copyright 2024 Chance Dinkins；Copyright (c) 2022 Chance Dinkins | https://github.com/chanced/jsonptr |
| keyboard-types | 0.8.3 | MIT OR Apache-2.0 | Copyright (c) 2017 Pyfisch | https://github.com/rust-windowing/keyboard-types |
| libc | 0.2.191 | MIT OR Apache-2.0 | Copyright (c) The Rust Project Developers | https://github.com/rust-lang/libc |
| litemap | 0.8.3 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. | https://github.com/unicode-org/icu4x |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | Copyright (c) 2016 The Rust Project Developers | https://github.com/Amanieu/parking_lot |
| log | 0.4.35 | MIT OR Apache-2.0 | Copyright (c) 2014 The Rust Project Developers | https://github.com/rust-lang/log |
| markup5ever | 0.39.0 | MIT OR Apache-2.0 | Copyright (c) 2014 The html5ever Project Developers | https://github.com/servo/html5ever |
| memchr | 2.8.3 | Unlicense OR MIT | Copyright (c) 2015 Andrew Gallant | https://github.com/BurntSushi/memchr |
| mime | 0.3.17 | MIT OR Apache-2.0 | Copyright (c) 2014 Sean McArthur | https://github.com/hyperium/mime |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 | Copyright 2013-2014 RAD Game Tools and Valve Software；Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC 等 5 项 | https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | Copyright 2013-2014 RAD Game Tools and Valve Software；Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC 等 5 项 | https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide |
| mio | 1.2.4 | MIT | Copyright (c) 2014 Carl Lerche and other MIO contributors | https://github.com/tokio-rs/mio |
| moxcms | 0.8.1 | BSD-3-Clause OR Apache-2.0 | Copyright 2024 Radzivon Bartoshyk；Copyright (c) Radzivon Bartoshyk. All rights reserved. | https://github.com/awxkee/moxcms |
| muda | 0.20.0 | Apache-2.0 OR MIT | Copyright (c) 2022-2022 Tauri Programme within The Commons Conservancy | https://github.com/tauri-apps/muda |
| new_debug_unreachable | 1.0.6 | MIT | Copyright (c) 2015 Jonathan Reem | https://github.com/mbrubeck/rust-debug-unreachable |
| num-conv | 0.2.2 | MIT OR Apache-2.0 | Copyright (c) Jacob Pratt | https://github.com/jhpratt/num-conv |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | Copyright (c) 2014 The Rust Project Developers | https://github.com/rust-num/num-traits |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | Copyright (c) Aleksey Kladov | https://github.com/matklad/once_cell |
| option-ext | 0.2.0 | MPL-2.0 | Copyright (c) Simon Ochsenreither | https://github.com/soc/option-ext |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | Copyright (c) 2016 The Rust Project Developers | https://github.com/Amanieu/parking_lot |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | Copyright (c) 2016 The Rust Project Developers | https://github.com/Amanieu/parking_lot |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | Copyright (c) 2013-2025 The rust-url developers | https://github.com/servo/rust-url/ |
| phf | 0.13.1 | MIT | Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi | https://github.com/rust-phf/rust-phf |
| phf_generator | 0.13.1 | MIT | Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi | https://github.com/rust-phf/rust-phf |
| phf_macros | 0.13.1 | MIT | Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi | https://github.com/rust-phf/rust-phf |
| phf_shared | 0.13.1 | MIT | Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi | https://github.com/rust-phf/rust-phf |
| pin-project-lite | 0.2.17 | Apache-2.0 OR MIT | Copyright (c) the pin-project-lite authors | https://github.com/taiki-e/pin-project-lite |
| plist | 1.10.3 | MIT | Copyright (c) 2015 Edward Barnard | https://github.com/ebarnard/rust-plist/ |
| png | 0.18.1 | MIT OR Apache-2.0 | Copyright (c) 2015 nwin | https://github.com/image-rs/image-png |
| potential_utf | 0.1.6 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. | https://github.com/unicode-org/icu4x |
| powerfmt | 0.2.1 | MIT OR Apache-2.0 | Copyright 2023 Jacob Pratt et al.；Copyright (c) 2023 Jacob Pratt et al. | https://github.com/jhpratt/powerfmt |
| precomputed-hash | 0.1.1 | MIT | Copyright (c) 2017 Emilio Cobos Álvarez | https://github.com/emilio/precomputed-hash |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | Copyright (c) David Tolnay；Copyright (c) Alex Crichton | https://github.com/dtolnay/proc-macro2 |
| pxfm | 0.1.30 | BSD-3-Clause OR Apache-2.0 | Copyright 2024 Radzivon Bartoshyk；Copyright (c) Radzivon Bartoshyk. All rights reserved. | https://github.com/awxkee/pxfm |
| quick-xml | 0.42.0 | MIT | Copyright (c) 2016 Johann Tuffe | https://github.com/tafia/quick-xml |
| quote | 1.0.47 | MIT OR Apache-2.0 | Copyright (c) David Tolnay | https://github.com/dtolnay/quote |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib | Copyright (c) 2019 Osspial；Copyright (c) 2020 Osspial | https://github.com/rust-windowing/raw-window-handle |
| ref-cast | 1.0.27 | MIT OR Apache-2.0 | Copyright (c) David Tolnay | https://github.com/dtolnay/ref-cast |
| ref-cast-impl | 1.0.27 | MIT OR Apache-2.0 | Copyright (c) David Tolnay | https://github.com/dtolnay/ref-cast |
| regex | 1.13.1 | MIT OR Apache-2.0 | Copyright (c) 2014 The Rust Project Developers | https://github.com/rust-lang/regex |
| regex-automata | 0.4.18 | MIT OR Apache-2.0 | Copyright (c) 2014 The Rust Project Developers | https://github.com/rust-lang/regex |
| regex-syntax | 0.8.11 | MIT OR Apache-2.0 | Copyright (c) 2014 The Rust Project Developers；Copyright © 1991-2018 Unicode, Inc. All rights reserved. | https://github.com/rust-lang/regex |
| rustc-hash | 2.1.3 | Apache-2.0 OR MIT | Copyright (c) The Rust Project Developers | https://github.com/rust-lang/rustc-hash |
| same-file | 1.0.6 | Unlicense OR MIT | Copyright (c) 2017 Andrew Gallant | https://github.com/BurntSushi/same-file |
| schemars | 0.8.22 | MIT | Copyright (c) 2019 Graham Esau | https://github.com/GREsau/schemars |
| schemars | 0.9.0 | MIT | Copyright (c) 2019 Graham Esau | https://github.com/GREsau/schemars |
| schemars | 1.2.3 | MIT | Copyright (c) 2019 Graham Esau | https://github.com/GREsau/schemars |
| schemars_derive | 0.8.22 | MIT | Copyright (c) 2019 Graham Esau | https://github.com/GREsau/schemars |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | Copyright (c) 2016-2019 Ulrik Sverdrup "bluss" and scopeguard developers | https://github.com/bluss/scopeguard |
| selectors | 0.38.0 | MPL-2.0 | Copyright (c) The Servo Project Developers | https://github.com/servo/stylo |
| semver | 1.0.28 | MIT OR Apache-2.0 | Copyright (c) David Tolnay | https://github.com/dtolnay/semver |
| serde | 1.0.229 | MIT OR Apache-2.0 | Copyright (c) Erick Tryzelaar；Copyright (c) David Tolnay | https://github.com/serde-rs/serde |
| serde-untagged | 0.1.9 | MIT OR Apache-2.0 | Copyright (c) David Tolnay | https://github.com/dtolnay/serde-untagged |
| serde_core | 1.0.229 | MIT OR Apache-2.0 | Copyright (c) Erick Tryzelaar；Copyright (c) David Tolnay | https://github.com/serde-rs/serde |
| serde_derive | 1.0.229 | MIT OR Apache-2.0 | Copyright (c) Erick Tryzelaar；Copyright (c) David Tolnay | https://github.com/serde-rs/serde |
| serde_derive_internals | 0.29.1 | MIT OR Apache-2.0 | Copyright (c) Erick Tryzelaar；Copyright (c) David Tolnay | https://github.com/serde-rs/serde |
| serde_json | 1.0.154 | MIT OR Apache-2.0 | Copyright (c) the json authors | https://github.com/serde-rs/json |
| serde_repr | 0.1.21 | MIT OR Apache-2.0 | Copyright (c) David Tolnay | https://github.com/dtolnay/serde-repr |
| serde_spanned | 1.1.2 | MIT OR Apache-2.0 | Copyright Individual contributors；Copyright (c) Individual contributors | https://github.com/toml-rs/toml |
| serde_with | 3.24.0 | MIT OR Apache-2.0 | Copyright (c) 2015 | https://github.com/jonasbb/serde_with/ |
| serde_with_macros | 3.24.0 | MIT OR Apache-2.0 | Copyright (c) 2015 | https://github.com/jonasbb/serde_with/ |
| serialize-to-javascript | 0.1.2 | MIT OR Apache-2.0 | Copyright (c) 2021 Chip Reed | https://github.com/chippers/serialize-to-javascript |
| serialize-to-javascript-impl | 0.1.2 | MIT OR Apache-2.0 | Copyright (c) 2021 Chip Reed | https://github.com/chippers/serialize-to-javascript |
| servo_arc | 0.4.3 | MIT OR Apache-2.0 | Copyright (c) The Servo Project Developers | https://github.com/servo/stylo |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | Copyright (c) 2006-2009 Graydon Hoare；Copyright (c) 2009-2013 Mozilla Foundation 等 3 项 | https://github.com/RustCrypto/hashes |
| simd-adler32 | 0.3.10 | MIT | Copyright (c) [2021] [Marvin Countryman] | https://github.com/mcountryman/simd-adler32 |
| siphasher | 1.0.4 | MIT OR Apache-2.0 | Copyright 2012-2016 The Rust Project Developers.；Copyright 2016-2026 Frank Denis. | https://github.com/jedisct1/rust-siphash |
| smallvec | 1.16.4 | MIT OR Apache-2.0 | Copyright (c) 2018 The Servo Project Developers | https://github.com/servo/rust-smallvec |
| socket2 | 0.6.5 | MIT OR Apache-2.0 | Copyright (c) 2014 Alex Crichton | https://github.com/rust-lang/socket2 |
| softbuffer | 0.4.8 | MIT OR Apache-2.0 | Copyright 2022 Kirill Chibisov | https://github.com/rust-windowing/softbuffer |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | Copyright (c) 2017 Robert Grosse | https://github.com/storyyeller/stable_deref_trait |
| string_cache | 0.9.0 | MIT OR Apache-2.0 | Copyright (c) 2012-2013 Mozilla Foundation | https://github.com/servo/string-cache |
| strsim | 0.11.1 | MIT | Copyright (c) 2015 Danny Guo；Copyright (c) 2016 Titus Wormer <tituswormer@gmail.com> 等 3 项 | https://github.com/rapidfuzz/strsim-rs |
| syn | 2.0.119 | MIT OR Apache-2.0 | Copyright (c) David Tolnay | https://github.com/dtolnay/syn |
| syn | 3.0.9 | MIT OR Apache-2.0 | Copyright (c) David Tolnay | https://github.com/dtolnay/syn |
| synstructure | 0.14.0 | MIT | Copyright 2016 Nika Layzell | https://github.com/mystor/synstructure |
| tao | 0.37.2 | Apache-2.0 | Copyright (c) Tauri Programme within The Commons Conservancy；Copyright (c) The winit contributors | https://github.com/tauri-apps/tao |
| tauri | 2.12.5 | Apache-2.0 OR MIT | Copyright (c) 2017 - Present Tauri Apps Contributors | https://github.com/tauri-apps/tauri |
| tauri-codegen | 2.7.4 | Apache-2.0 OR MIT | Copyright (c) 2017 - Present Tauri Apps Contributors | https://github.com/tauri-apps/tauri |
| tauri-macros | 2.7.4 | Apache-2.0 OR MIT | Copyright (c) 2017 - Present Tauri Apps Contributors | https://github.com/tauri-apps/tauri |
| tauri-runtime | 2.12.2 | Apache-2.0 OR MIT | Copyright (c) 2017 - Present Tauri Apps Contributors | https://github.com/tauri-apps/tauri |
| tauri-runtime-wry | 2.12.3 | Apache-2.0 OR MIT | Copyright (c) 2017 - Present Tauri Apps Contributors | https://github.com/tauri-apps/tauri |
| tauri-utils | 2.10.2 | Apache-2.0 OR MIT | Copyright (c) 2017 - Present Tauri Apps Contributors | https://github.com/tauri-apps/tauri |
| tendril | 0.5.1 | MIT OR Apache-2.0 | Copyright (c) 2015 Keegan McAllister | https://github.com/servo/html5ever |
| thiserror | 2.0.21 | MIT OR Apache-2.0 | Copyright (c) David Tolnay | https://github.com/dtolnay/thiserror |
| thiserror-impl | 2.0.21 | MIT OR Apache-2.0 | Copyright (c) David Tolnay | https://github.com/dtolnay/thiserror |
| time | 0.3.55 | MIT OR Apache-2.0 | Copyright (c) Jacob Pratt et al. | https://github.com/time-rs/time |
| time-core | 0.1.9 | MIT OR Apache-2.0 | Copyright (c) Jacob Pratt et al. | https://github.com/time-rs/time |
| time-macros | 0.2.32 | MIT OR Apache-2.0 | Copyright (c) Jacob Pratt et al. | https://github.com/time-rs/time |
| tinystr | 0.8.5 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. | https://github.com/unicode-org/icu4x |
| tinyvec | 1.13.3 | Zlib OR Apache-2.0 OR MIT | Copyright (c) 2019 Daniel "Lokathor" Gee. | https://github.com/Lokathor/tinyvec |
| tokio | 1.54.1 | MIT | Copyright (c) Tokio Contributors | https://github.com/tokio-rs/tokio |
| toml | 1.1.8+spec-1.1.0 | MIT OR Apache-2.0 | Copyright Individual contributors；Copyright (c) Individual contributors | https://github.com/toml-rs/toml |
| toml_datetime | 1.1.2+spec-1.1.0 | MIT OR Apache-2.0 | Copyright Individual contributors；Copyright (c) Individual contributors | https://github.com/toml-rs/toml |
| toml_parser | 1.1.5+spec-1.1.0 | MIT OR Apache-2.0 | Copyright Individual contributors；Copyright (c) Individual contributors | https://github.com/toml-rs/toml |
| toml_writer | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | Copyright Individual contributors；Copyright (c) Individual contributors | https://github.com/toml-rs/toml |
| tracing | 0.1.44 | MIT | Copyright (c) 2019 Tokio Contributors | https://github.com/tokio-rs/tracing |
| tracing-core | 0.1.36 | MIT | Copyright (c) 2019 Tokio Contributors；Copyright (c) 2014 Mathijs van de Nes | https://github.com/tokio-rs/tracing |
| tray-icon | 0.25.1 | MIT OR Apache-2.0 | Copyright (c) 2022-2022 Tauri Programme within The Commons Conservancy | https://github.com/tauri-apps/tray-icon |
| typeid | 1.0.3 | MIT OR Apache-2.0 | Copyright (c) David Tolnay | https://github.com/dtolnay/typeid |
| typenum | 1.20.1 | MIT OR Apache-2.0 | Copyright 2014 Paho Lurie-Gregg；Copyright (c) 2014 Paho Lurie-Gregg | https://github.com/paholg/typenum |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | Copyright © 1991-2023 Unicode, Inc. | https://github.com/dtolnay/unicode-ident |
| unicode-segmentation | 1.13.3 | MIT OR Apache-2.0 | Copyright (c) 2015 The Rust Project Developers | https://github.com/unicode-rs/unicode-segmentation |
| url | 2.5.8 | MIT OR Apache-2.0 | Copyright (c) 2013-2025 The rust-url developers | https://github.com/servo/rust-url |
| urlpattern | 0.6.0 | MIT | Copyright (c) 2021 the Deno authors | https://github.com/denoland/rust-urlpattern |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT | Copyright Mozilla Foundation | https://github.com/hsivonen/utf8_iter |
| utf_types | 1.0.0 | Apache-2.0 OR MIT | Copyright Mozilla Foundation | https://github.com/hsivonen/utf_types |
| uuid | 1.29.0 | Apache-2.0 OR MIT | Copyright (c) 2014 The Rust Project Developers；Copyright (c) 2018 Ashley Mannix, Christopher Armstrong, Dylan DPC, Hunar Roop Kahlon | https://github.com/uuid-rs/uuid |
| walkdir | 2.5.0 | Unlicense OR MIT | Copyright (c) 2015 Andrew Gallant | https://github.com/BurntSushi/walkdir |
| web-time | 1.1.0 | MIT OR Apache-2.0 | Copyright 2023 dAxpeDDa；Copyright (c) 2023 dAxpeDDa | https://github.com/daxpedda/web-time |
| web_atoms | 0.2.6 | MIT OR Apache-2.0 | Copyright (c) 2014 The html5ever Project Developers | https://github.com/servo/html5ever |
| webview2-com | 0.39.1 | MIT | Copyright (c) the webview2-rs authors | https://github.com/wravery/webview2-rs |
| webview2-com-macros | 0.8.1 | MIT | Copyright (c) the webview2-rs authors | https://github.com/wravery/webview2-rs |
| webview2-com-sys | 0.39.1 | MIT | Copyright (c) the webview2-rs authors | https://github.com/wravery/webview2-rs |
| winapi-util | 0.1.11 | Unlicense OR MIT | Copyright (c) 2017 Andrew Gallant | https://github.com/BurntSushi/winapi-util |
| window-vibrancy | 0.8.1 | Apache-2.0 OR MIT | Copyright (c) 2020-2022 Tauri Programme within The Commons Conservancy | https://github.com/tauri-apps/tauri-plugin-vibrancy |
| windows | 0.62.2 | MIT OR Apache-2.0 | Copyright (c) Microsoft Corporation. | https://github.com/microsoft/windows-rs |
| windows-collections | 0.3.2 | MIT OR Apache-2.0 | Copyright (c) Microsoft Corporation. | https://github.com/microsoft/windows-rs |
| windows-core | 0.62.2 | MIT OR Apache-2.0 | Copyright (c) Microsoft Corporation. | https://github.com/microsoft/windows-rs |
| windows-future | 0.3.2 | MIT OR Apache-2.0 | Copyright (c) Microsoft Corporation. | https://github.com/microsoft/windows-rs |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 | Copyright (c) Microsoft Corporation. | https://github.com/microsoft/windows-rs |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 | Copyright (c) Microsoft Corporation. | https://github.com/microsoft/windows-rs |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | Copyright (c) Microsoft Corporation. | https://github.com/microsoft/windows-rs |
| windows-numerics | 0.3.1 | MIT OR Apache-2.0 | Copyright (c) Microsoft Corporation. | https://github.com/microsoft/windows-rs |
| windows-result | 0.4.1 | MIT OR Apache-2.0 | Copyright (c) Microsoft Corporation. | https://github.com/microsoft/windows-rs |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 | Copyright (c) Microsoft Corporation. | https://github.com/microsoft/windows-rs |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | Copyright (c) Microsoft Corporation. | https://github.com/microsoft/windows-rs |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 | Copyright (c) Microsoft Corporation. | https://github.com/microsoft/windows-rs |
| windows-version | 0.1.7 | MIT OR Apache-2.0 | Copyright (c) Microsoft Corporation. | https://github.com/microsoft/windows-rs |
| winnow | 1.0.4 | MIT | Copyright (c) the winnow authors | https://github.com/winnow-rs/winnow |
| writeable | 0.6.4 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. | https://github.com/unicode-org/icu4x |
| wry | 0.57.1 | Apache-2.0 OR MIT | Copyright (c) 2020-2023 Ngo Iok Ui & Tauri Programme within The Commons Conservancy | https://github.com/tauri-apps/wry |
| yoke | 0.8.4 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. | https://github.com/unicode-org/icu4x |
| yoke-derive | 0.8.4 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. | https://github.com/unicode-org/icu4x |
| zerofrom | 0.1.8 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. | https://github.com/unicode-org/icu4x |
| zerofrom-derive | 0.1.8 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. | https://github.com/unicode-org/icu4x |
| zerotrie | 0.2.5 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. | https://github.com/unicode-org/icu4x |
| zerovec | 0.11.9 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. | https://github.com/unicode-org/icu4x |
| zerovec-derive | 0.11.7 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. | https://github.com/unicode-org/icu4x |
| zlib-rs | 0.6.8 | Zlib | (C) 2024 Trifecta Tech Foundation | https://github.com/trifectatechfoundation/zlib-rs |
| zmij | 1.0.23 | MIT | Copyright (c) David Tolnay | https://github.com/dtolnay/zmij |
| zune-core | 0.5.3 | MIT OR Apache-2.0 OR Zlib | Copyright (c) zune-image developers | https://github.com/etemesi254/zune-image |
| zune-jpeg | 0.5.15 | MIT OR Apache-2.0 OR Zlib | Copyright (c) zune-image developers | https://github.com/etemesi254/zune-image/tree/dev/crates/zune-jpeg |

## 构建工具（不随程序分发）

以下 crate 仅由 `build-dependencies` 引入，于编译期运行，不编入程序。

| 组件 | 版本 | 许可证（SPDX） | 版权持有者 | 源码 |
|---|---|---|---|---|
| autocfg | 1.5.1 | Apache-2.0 OR MIT | Copyright (c) 2018 Josh Stone | https://github.com/cuviper/autocfg |
| cargo_toml | 1.0.1 | Apache-2.0 OR MIT | Copyright (c) Kornel | https://gitlab.com/lib.rs/cargo_toml |
| cc | 1.11.0 | MIT OR Apache-2.0 | Copyright (c) 2014 Alex Crichton | https://github.com/rust-lang/cc-rs |
| embed-resource | 3.0.12 | MIT | Copyright (c) 2017 nabijaczleweli | https://github.com/nabijaczleweli/rust-embed-resource |
| find-msvc-tools | 0.1.15 | MIT OR Apache-2.0 | Copyright (c) 2014 Alex Crichton | https://github.com/rust-lang/cc-rs |
| phf_codegen | 0.13.1 | MIT | Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi | https://github.com/rust-phf/rust-phf |
| rustc_version | 0.4.1 | MIT OR Apache-2.0 | Copyright (c) 2016 The Rust Project Developers | https://github.com/djc/rustc-version-rs |
| shlex | 2.0.1 | MIT OR Apache-2.0 | Copyright 2015 Nicholas Allegra (comex).；Copyright (c) 2015 Nicholas Allegra (comex). | https://github.com/comex/rust-shlex |
| static_vcruntime | 3.0.0 | MIT OR Apache-2.0 OR Zlib | Copyright (c) 2021 Chris Denton. | https://github.com/ChrisDenton/static_vcruntime |
| string_cache_codegen | 0.6.1 | MIT OR Apache-2.0 | Copyright (c) 2012-2013 Mozilla Foundation | https://github.com/servo/string-cache |
| tauri-build | 2.7.4 | Apache-2.0 OR MIT | Copyright (c) 2017 - Present Tauri Apps Contributors | https://github.com/tauri-apps/tauri |
| tauri-winres | 0.3.7 | MIT | Copyright (c) 2023 - Present Tauri Apps Contributors；Copyright (c) 2016 Max Resch | https://github.com/tauri-apps/winres |
| version_check | 0.9.5 | MIT OR Apache-2.0 | Copyright (c) 2017-2018 Sergio Benitez | https://github.com/SergioBenitez/version_check |
| vswhom | 0.1.0 | MIT | Copyright (c) 2019 nabijaczleweli | https://github.com/nabijaczleweli/vswhom.rs |
| vswhom-sys | 0.1.3 | MIT | Copyright (c) 2019 nabijaczleweli | https://github.com/nabijaczleweli/vswhom-sys.rs |
| winreg | 0.56.0 | MIT | Copyright (c) 2015 Igor Shaula | https://github.com/gentoo90/winreg-rs |

## 字体

| 组件 | 版本 | 许可证（SPDX） | 版权持有者 | 源码 |
|---|---|---|---|---|
| Inter | — | OFL-1.1 | Copyright (c) 2016 The Inter Project Authors | https://github.com/rsms/inter |
| Noto Sans SC | — | OFL-1.1 | Copyright 2014-2021 Adobe (http://www.adobe.com/), with Reserved Font Name 'Source' | https://fonts.google.com/noto/specimen/Noto+Sans+SC |

字体子集化说明：为减小体积，`src/assets/*.woff2` 仅保留界面实际用到的字符，属 OFL 1.1 意义上的修改版本，仍按 OFL 1.1 分发，并保留原版权声明。

## 图标

| 组件 | 版本 | 许可证（SPDX） | 版权持有者 | 源码 |
|---|---|---|---|---|
| Lucide Icons | — | ISC AND MIT | Copyright (c) 2026 Lucide Icons and Contributors；Copyright (c) 2013-present Cole Bemis | https://github.com/lucide-icons/lucide |

Lucide 图标中源自 Feather 的部分依 MIT 许可使用，其余依 ISC 许可使用；两份许可全文均见 [`licenses/`](./licenses/)。

## 外部组件（不随程序分发）

视频探测、转封装与预览转码通过独立进程调用用户本机已安装的 FFmpeg（`ffmpeg.exe`、`ffprobe.exe`），本项目未包含、也未随安装包分发 FFmpeg 的程序或源码。FFmpeg 按其自身许可证（常见为 GPL-3.0-only）授权，其获取与合规由用户自行负责。

## 许可证全文

各许可证全文见 [`licenses/`](./licenses/)，文件名即 SPDX 标识：

- [`licenses/MIT.txt`](./licenses/MIT.txt) — MIT License（221 个组件）
- [`licenses/Apache-2.0.txt`](./licenses/Apache-2.0.txt) — Apache License, Version 2.0（167 个组件）
- [`licenses/BSD-3-Clause.txt`](./licenses/BSD-3-Clause.txt) — BSD 3-Clause License（6 个组件）
- [`licenses/ISC.txt`](./licenses/ISC.txt) — ISC License（1 个组件）
- [`licenses/Zlib.txt`](./licenses/Zlib.txt) — zlib License（10 个组件）
- [`licenses/MPL-2.0.txt`](./licenses/MPL-2.0.txt) — Mozilla Public License Version 2.0（5 个组件）
- [`licenses/Unicode-3.0.txt`](./licenses/Unicode-3.0.txt) — Unicode License v3（19 个组件）
- [`licenses/Unlicense.txt`](./licenses/Unlicense.txt) — The Unlicense（11 个组件）
- [`licenses/0BSD.txt`](./licenses/0BSD.txt) — BSD Zero Clause License（1 个组件）
- [`licenses/CC0-1.0.txt`](./licenses/CC0-1.0.txt) — Creative Commons CC0 1.0 Universal（1 个组件）
- [`licenses/MIT-0.txt`](./licenses/MIT-0.txt) — MIT No Attribution（1 个组件）
- [`licenses/OFL-1.1.txt`](./licenses/OFL-1.1.txt) — SIL Open Font License 1.1（2 个组件）

## 说明

- SPDX 表达式取自各组件元数据；`OR` 表示可任选其一，`AND` 表示需同时遵守，对应许可证全文均已随附。
- 版权持有者取各组件许可文件中的版权行原文；未附版权行的按作者字段或仓库名称列出。
- 本声明不改变各组件的原有许可。
