# Kiểm chứng CIRNET Contracts

[English](../en/verification.md) · [Tài liệu](index.md)

[Đường cơ sở Foundation](foundation-baseline.md) mô tả cấu hình tích hợp,
hồ sơ tương thích và nguồn gốc artifact.

## Cấp phát phiên

Đặt `CIRNET_ARTIFACTS_DIR` thành đường dẫn tuyệt đối bên ngoài mọi checkout, worktree và thư mục Git tham gia. Công cụ Node tạo một phiên có chủ sở hữu ở đó. Với kiểm chứng nhiều kho, đặt `CIRNET_ARTIFACTS_CONTEXT` để khai báo chủ phiên và các thư mục gốc tham gia. Xem [hướng dẫn công cụ cấp phát](../../packages/artifact-paths/README.md).

## Chạy kiểm tra

Chạy `cargo fmt --all --check`, `cargo test --locked` và bộ kiểm thử hồi quy SDK theo [hướng dẫn build native](native.md). Workflow Windows kiểm chứng gói native, crate, descriptor RPC và gói npm được sinh. Từ thư mục gốc của checkout, workflow đóng gói công cụ cấp phát dành cho phát triển bằng `npm pack ./packages/artifact-paths --ignore-scripts --pack-destination <sdk-output>`. Ứng viên hệ thống còn dùng đúng bản Remote xuất và ghi mã băm mã nguồn, manifest và crate Contracts.

Chạy bộ kiểm tra ánh xạ trước khi đóng gói để đối chiếu bản sao phân phối với tệp nguồn chuẩn.

~~~sh
node tools/resource-layout.mjs --check
~~~

Chạy `cargo test --locked --test hardware_v2_parity` để đối chiếu descriptor
chuẩn với [fixture RPC v2 cũ](../../tests/fixtures/rpc/legacy-v2/rpc_v2.proto).
Trình kiểm tra gói xác nhận crate chứa đầu vào build này, gói chạy cung cấp
descriptor chuẩn và hồ sơ lịch sử nằm ngoài cả hai gói.

## Kiểm chứng adapter trao đổi

Build crate Contracts mặc định từ thư mục gốc. Dùng manifest adapter riêng
khi kiểm tra ánh xạ Format Core. Adapter nội bộ chọn Format Core 0.2.0 ở
`9da9a3fdf37ba757b34146d81cc7c1666ec8bf87` với feature mặc định tắt.
Lockfile của adapter ghi revision đã chọn. Khi cache Git không có object
chính xác, dùng bản sao tạm của mã nguồn và chọn checkout Format cục bộ
đã xác minh ở cả adapter và Project Manager.

Consumer độc lập dùng checkout Project Manager ở thư mục bên cạnh. Đặt
`CIRNET_INTEGRATED_GRAPH` thành đường dẫn mới để xuất đồ thị 1.3.

~~~sh
cargo test --manifest-path tests/foundation_consumer/Cargo.toml
node tests/foundation_consumer/check_browser.mjs "$CIRNET_INTEGRATED_GRAPH"
~~~

Luồng native đối chiếu chuỗi tọa độ có dấu 64 bit, từ bộ nhớ 64 bit, revision
bị trộn và bố trí đã ghi. Kiểm tra trình duyệt dùng trình xác thực cấu trúc
sinh tự động trên cùng đồ thị. Xem [profile trao đổi](api/circuit-graph.md#trao-đổi-circuitgraph-13).

## Kiểm chứng tính tương thích với kết quả tham chiếu đã chốt

Từ checkout Contracts, dùng Windows PowerShell 7, CPython 3.14.4 x64 và bộ công cụ Rust đã chốt. Cấp phát và xuất một `CIRNET_ARTIFACTS_SESSION` mới, sau đó chạy cùng phép đối chiếu với workflow Windows.

~~~powershell
./tools/test-native-parity.ps1
~~~

Để chạy ngoại tuyến, cung cấp `-Wheelhouse <path>` trỏ đến kho wheel cục bộ chứa các gói bên thứ ba đã khóa. Trỏ `CARGO_HOME` đến bộ nhớ đệm chứa các crate Rust đã khóa và đặt `CARGO_NET_OFFLINE=true` trong môi trường build.

146 ca kiểm tra hồ sơ xác thực, biên số học, giải mã và lỗi NCAP, mã hóa lại NCAP theo dạng chuẩn và thời điểm của frame, cùng descriptor Hardware RPC. [Dữ liệu kiểm chứng](../../tests/fixtures/README.md) ghi các kết quả mong đợi từ Contracts 0.1.2 và nguồn gốc của chúng. Xem mã băm của dữ liệu kiểm thử và binding trong tệp `native-parity/inputs.json` của phiên. Trình chạy chỉ bật `python-tests` cho phép đối chiếu này.

## Kiểm tra công cụ cấp phát dành cho phát triển

Workflow Windows cũng chạy kiểm thử công cụ cấp phát Node và cầu nối Python. Đặt `ALLOCATOR_TEST_SOURCE` thành checkout Contracts, `ALLOCATOR_TEST_SCRATCH` thành thư mục trong phiên thuộc sở hữu và `PYTHONPATH` thành đường dẫn tuyệt đối của `packages/artifact-paths` để chạy các kiểm tra sau tại máy cục bộ:

~~~powershell
node --test packages/artifact-paths/test/artifact-paths.test.mjs
python -B -m unittest discover -s packages/artifact-paths/test -p test_python_bridge.py
~~~

## Kiểm chứng bố cục toàn kho

Ứng viên cục bộ dựa trên `ea36339ffc6287a9619956a3a98698882d624d17`.
Các kiểm tra chạy trên Windows x64 với Rust 1.99.1 và Node 26.12.1.

| Trạng thái | Bằng chứng |
| --- | --- |
| PASS | `cargo build --offline --locked --release`, Clippy nghiêm ngặt, Rustdoc, 44 bài kiểm thử Rust mặc định và sáu bài kiểm tra sinh mã. Giữ đủ 50 tên bài kiểm thử của mốc gốc. |
| PASS | `node tools/resource-layout.mjs --check` xác minh 41 ánh xạ. Gói native giữ 61 đường dẫn tài nguyên, gồm manifest runtime gốc. Descriptor Hardware RPC giống từng byte. |
| PASS | Sinh lại 49 artifact. Chỉ fingerprint nguồn phụ thuộc đường dẫn thay đổi. SDK sinh từ crate đóng gói và OpenAPI lưu trong kho giống từng byte với gói npm đối chiếu. |
| PASS | Adapter, consumer chiếu và lập kế hoạch nhập độc lập, cùng các kiểm tra trình duyệt chạy với checkout Format Core tại `96be1206534e337b2b05f7942aeb2474a3a56cf6`. |
| BLOCKED | Cargo ngoại tuyến thiếu object Git Format chính xác và `indoc 2.0.8` cho binding PyO3 tùy chọn. |
| NOT_RUN | Các nền tảng khác, bản bàn giao OpenAPI mới từ Remote và kiểm chứng hiệu năng toàn diện. |

[Đường dẫn trong kho và tương thích](contract-reference.md)

## Bằng chứng tái cấu trúc

Mốc đối chiếu là Contracts `38ab976d32b3a670965ebb5d0bcc5e01fc4c4b0c`.
Kiểm chứng cục bộ trên Windows x64 dùng Rust 1.99.1 và Node 26.12.1.

| Trạng thái | Kiểm tra |
| --- | --- |
| PASS | Build release theo lockfile, Clippy nghiêm ngặt, Rustdoc và 44 bài kiểm thử Rust mặc định. Danh sách kiểm thử cũ được giữ. |
| PASS | Sáu bài kiểm tra sinh mã, gồm đối chiếu bố cục nguồn cũ và từ chối đầu vào fixture trùng. Mốc gốc và ứng viên sinh 49 tệp cùng đường dẫn. 48 tệp giống từng byte. |
| PASS | Dấu vân tay schema công khai và OpenAPI chuẩn hóa giữ nguyên. Dấu vân tay nguồn chuẩn đổi từ `8e6960a182729e34179503401493a8c39982b73f1f28e53d21b22428e942618b` sang `3257bcbb7b70c365dfc14823cb3b8d58c569068e0818933429f45c0e548c303d` do chuyển vị trí đầu vào kiểm tra ngữ nghĩa. |
| PASS | Adapter và consumer độc lập dùng checkout Format Core cục bộ tại `96be1206534e337b2b05f7942aeb2474a3a56cf6` và Project Manager tại `3c1bdc29780d748dfd64ec819a203679fc27c0f7`. Bộ kiểm tra trình duyệt chấp nhận kết quả chiếu và từ chối sáu biến thể sai. |
| PASS | Gói native Windows và crate Rust qua trình kiểm chứng gói. SDK sinh từ checkout và từ crate đã đóng gói giống từng byte với mốc SDK khi dùng bản bàn giao OpenAPI lưu trong kho. |
| PASS | Cả 20 bài kiểm thử cấp phát và ba bài kiểm thử cầu nối Python đều đạt. |
| BLOCKED | Đã cài ngoại tuyến các wheel đối chứng Python theo lockfile. Cargo thiếu dependency Rust tùy chọn `indoc 2.0.8` nên chưa build được binding kiểm thử PyO3 ngoại tuyến. |
| BLOCKED | Cache Cargo ngoại tuyến chưa phân giải được nguồn Git chính xác của adapter. |
| NOT_RUN | Kiểm chứng release trên hệ điều hành khác và bàn giao Remote mới. |

Xem đường dẫn tài nguyên giữ lại, phiên bản hỗ trợ và bảng trước/sau trong
[bảng tra hợp đồng](contract-reference.md).

## Rà soát và dọn dẹp

Lưu đầu ra thô trong phiên bên ngoài kho. Rà soát manifest và log kiểm thử, sau đó ghi bản tóm tắt đã duyệt cùng định danh artifact chính xác. Khi hoàn tất, xóa phiên thuộc sở hữu bằng `node packages/artifact-paths/artifact-paths.mjs --cleanup <session>`.

## Lưu trữ phát triển cục bộ

Đặt `CIRNET_LOCAL_STORAGE_ROOT` thành thư mục cục bộ hiện hữu ngoài repo để cấp phát theo định danh GitHub chính tắc. Thứ tự chọn thư mục cha là giá trị chỉ định, `CIRNET_ARTIFACTS_DIR`, namespace của repo, rồi thư mục tạm hệ điều hành. Thư mục gốc cấu hình vẫn được kiểm tra khi ghi đè. Phiên thừa kế phải thuộc thư mục cha đã chọn. Worktree dùng chung namespace và có quyền sở hữu phiên riêng.

<!-- source: docs/en/verification.md -->
<!-- source-sha256: 58831362c599014296374e704582543e6fa611d19e2df6a195205f404a1313ce -->
