# Đường cơ sở Unified Foundation

[English](../en/foundation-baseline.md) · [Kiểm chứng](verification.md)

[Cấu hình máy đọc](../../tests/foundation_consumer/selection.json) xác định
ghi phiên bản kho, toolchain, digest lockfile và định danh Git cần cho kiểm
chứng. `1.0.0-candidate.2` đang chờ duyệt commit đợt hoàn tất. Trường revision
và cây Git để trống khiến workflow dừng trước khi checkout nguồn. API đã công
bố tại `ac2281a` cung cấp bộ phụ thuộc nhất quán cho kiểm thử cục bộ. Bộ cuối
sẽ dùng commit Format Core đã duyệt chứa bản sửa đợt hoàn tất. Phiên bản
Foundation độc lập với phiên bản gói và schema.

## Ma trận tương thích

| Phạm vi | Trạng thái | Hồ sơ và cam kết |
| --- | --- | --- |
| Lưu trữ dự án gốc | CURRENT | Format Core 0.2.0 quản lý Manifest, Envelope và Package trong `spec/core`. Hồ sơ `.cirlib`, `.cirsch` và `.cir3d` 1.1 giữ ID theo phạm vi, liên kết đúng revision và metadata mở rộng. |
| Dữ liệu gốc lịch sử | SUPPORTED | Giữ schema kỹ thuật 1.0, trình đọc định dạng hiện có và các hồ sơ PCB/CAD. Áp dụng chính sách schema, chuyển đổi và codec của Format Core được chọn. |
| API Rust | CURRENT | Format Core quản lý lưu trữ, giới hạn, kiểm chứng và phục hồi. Project Manager quản lý phiên, context có giới hạn, lệnh và snapshot. Adapter tùy chọn dùng Format Core portable và Contracts Core. |
| CircuitGraph 1.3 | CURRENT | Đọc, kiểm chứng và ghi xác định bằng native, DTO và validator sinh cho SDK, cùng đầu ra migrate. Tọa độ sơ đồ là chuỗi thập phân nanômét 64 bit có dấu. Tọa độ lắp ráp dùng milimét binary64 hữu hạn và quaternion XYZW hệ tay phải. |
| CircuitGraph 1.0–1.2 | LEGACY | Giữ schema, trình đọc, kiểm chứng và migrate đã phát hành. Giữ byte nguồn và cung cấp catalog, bố trí hoặc ánh xạ ID khi chuyển đổi cần ngữ cảnh. |
| SDK, RPC và hồ sơ wire | SUPPORTED | Giữ các export và hành vi validator của `@cirnet/contracts`, Hardware RPC v2, hồ sơ OpenAPI hiện có và fixture NCAP. |
| Chiếu và nhập | CURRENT | Bản chiếu ghi nguồn gốc manifest và digest tài sản từ bộ đọc. Adapter tự kiểm tra digest từng tài liệu gốc đã đệm. Kế hoạch nhập sơ đồ dùng ánh xạ tường minh, qua Project Manager và kiểm chứng của Format Core. |
| Giới hạn tài nguyên | CURRENT | Format Core quản lý giới hạn đọc, byte, đồ thị và gói. Project Manager giới hạn tổng context đệm. Contracts Core và adapter áp dụng giới hạn trao đổi và chiếu hiện có. |

`CURRENT` dùng cho dữ liệu mới. `SUPPORTED` được duy trì song song.
`LEGACY` giữ hành vi lịch sử và quy định điều kiện chuyển đổi.
`RETIRED` cần quyết định vòng đời riêng. Đợt này giữ đầy đủ khả năng hiện có.

Dữ liệu gốc quyết định kết nối điện và revision phụ thuộc. Đọc dự án không
phân giải phụ thuộc qua mạng. Giữ manifest, byte tài nguyên, gói hay snapshot
đã kiểm chứng cùng trình đọc và cấu hình phụ thuộc tương ứng để phục hồi. Khi
cần migrate, dùng hồ sơ tương thích phù hợp và giữ nguyên byte nguồn.
Kiểm chứng hợp đồng, quyền thực thi, cấu trúc vật lý thực tế và an toàn điện
là các phạm vi riêng.

## Chạy kiểm chứng

Workflow **Unified Foundation integration** chạy trên Windows x64, Linux x64
và macOS. Linux kiểm tra MSRV của từng thành phần, kể cả adapter, và chạy smoke WASM của Format Core và Project
Manager trong Node. Hồ sơ package-only WASM của Format Core được kiểm tra biên
dịch. Windows giữ gói native và chạy đối chiếu lịch sử. Linux và macOS kiểm tra
CLI, descriptor và crate native. Contracts Core và adapter chạy theo cấu hình
native.

Workflow xác minh commit, cây Git, lockfile, revision Format Core mà Cargo phân
giải, lockfile SDK và dấu vân tay schema. Artifact lưu cấu hình, môi trường Cargo
và npm, thông tin trình biên dịch, byte đầu ra cùng kiểm kê SHA-256. Gói SDK từ
hai lượt sinh phải trùng byte. Hồ sơ đủ điều kiện cần digest đầu ra cho từng nền
tảng, gồm bản phân phối native, crate Rust, descriptor Hardware RPC, SDK,
đồ thị trao đổi và module WASM khi áp dụng.

Khi có commit đã duyệt, cập nhật pin Format Core và lockfile rồi chọn đúng các
commit Manager và Contracts dùng pin đó. Checkout điều khiển workflow có thể
chọn commit Contracts trước nó. Commit Contracts được chọn và checkout điều
khiển phải có cùng lockfile consumer. Ghi riêng kiểm chứng cục bộ dùng phụ
thuộc đường dẫn và kiểm chứng theo đúng commit.

Ví dụ `workloads` trong consumer đo fixture kỹ thuật nhỏ, vừa và lớn. Chạy
`cargo run --locked --release --example workloads` từ thư mục consumer.
Thêm `-- --validate` để đo kiểm chứng kỹ thuật toàn bộ, kiểm chứng có dữ
kiện tái sử dụng và tập phụ thuộc. Dùng cùng ví dụ, feature và trình biên
dịch giữa các bộ nguồn. Dùng `-- --serialize` để đo riêng kiểm chứng đồ thị
và mã hóa JSON.

SHA commit nhận diện revision và lịch sử Git. SHA cây Git nhận diện cây nguồn.
SHA-256 kiểm kê nguồn tính trên danh sách đường dẫn và băm file đã mô tả.
SHA-256 revision nội dung tính trên byte tài nguyên gốc. SHA-256 artifact tính
trên byte đầu ra. Lưu các giá trị cùng bộ kiểm chứng, nguồn và cấu hình build.

<!-- source: docs/en/foundation-baseline.md -->
<!-- source-sha256: 2f593da8d5c620f9799e8f19822089067934540d58518def7bea4ede8d634d40 -->
