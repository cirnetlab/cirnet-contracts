# Đường cơ sở Unified Foundation

[English](../en/foundation-baseline.md) · [Kiểm chứng](verification.md)

[Cấu hình máy đọc](../../tests/foundation_consumer/selection.json) ghi định
danh nguồn và cấu hình kiểm chứng của `1.0.0-candidate.2`. Format Core được cố
định tại `9da9a3fdf37ba757b34146d81cc7c1666ec8bf87`. Commit này chứa bản tái
sử dụng dữ kiện sơ đồ đã được kiểm chứng trong Phase 1 Closure. Các trường
revision và cây Git còn lại lấy từ commit Manager và Contracts đã duyệt chứa
pin cuối. Workflow yêu cầu đủ các định danh này trước khi checkout nguồn.

## Ma trận tương thích

| Phạm vi | Trạng thái | Hồ sơ và cam kết |
| --- | --- | --- |
| Lưu trữ dự án gốc | CURRENT | Format Core 0.2.0 quản lý Manifest, Envelope và Package trong `spec/core`. Hồ sơ `.cirlib`, `.cirsch` và `.cir3d` 1.1 giữ ID theo phạm vi, liên kết đúng revision và metadata mở rộng. |
| Dữ liệu gốc lịch sử | SUPPORTED | Giữ schema kỹ thuật 1.0, trình đọc định dạng hiện có và các hồ sơ PCB/CAD. Áp dụng chính sách schema, chuyển đổi và codec của Format Core được chọn. |
| API Rust | CURRENT | Format Core quản lý lưu trữ, giới hạn, kiểm chứng và phục hồi. Project Manager quản lý phiên, context có giới hạn, lệnh và snapshot. Adapter tùy chọn dùng Format Core portable và Contracts Core. |
| CircuitGraph 1.3 | CURRENT | Đọc, kiểm chứng và ghi xác định bằng native, DTO và validator sinh cho SDK, cùng đầu ra migrate. Tọa độ sơ đồ là chuỗi thập phân nanômét 64 bit có dấu. Tọa độ lắp ráp dùng milimét binary64 hữu hạn và quaternion XYZW hệ tay phải. |
| CircuitGraph 1.0–1.2 | LEGACY | Bản Foundation đã chốt giữ schema, trình đọc, bộ kiểm chứng và bộ chuyển đổi. [Hướng dẫn khôi phục](api/circuit-graph.md#khôi-phục-ngoại-tuyến) chỉ nơi lấy các phiên bản này. |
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

## Chọn phụ thuộc và bảo trì đường cơ sở

HEAD của mỗi kho theo dõi quá trình phát triển độc lập. Pin Git chọn một
commit phụ thuộc bất biến và lockfile ghi cách phân giải có thể tái lập.
Đường cơ sở Foundation ghi bộ revision nguồn, hợp đồng, phụ thuộc và artifact
đã kiểm chứng. Phiên bản kho, gói, schema, giao thức, SDK và Foundation độc lập.

| Thay đổi | Quyết định về phụ thuộc |
| --- | --- |
| Tài liệu, README hoặc changelog | Giữ revision đã chọn. |
| HEAD của kho tiến lên | Giữ revision đã chọn. |
| Thay đổi nội bộ mà bộ tiêu thụ không cần | Giữ revision đã chọn. |
| API hoặc khả năng bộ tiêu thụ cần | Rà soát rồi cập nhật tường minh pin bị ảnh hưởng. |
| Bản sửa tính đúng đắn hoặc bảo mật có liên quan | Rà soát rồi cập nhật tường minh pin bị ảnh hưởng. |
| Đường cơ sở Foundation mới | Chủ động chọn và kiểm chứng các revision bất biến. |

Dùng pin commit đầy đủ. Workflow tích hợp đối chiếu kết quả phân giải đã
khóa và định danh nguồn với cấu hình đã chọn. Commit điều khiển đã duyệt có
thể ghi bằng chứng kiểm chứng trong khi giữ nguyên các commit nguồn.

Khi nâng cấp, ghi lý do, chọn revision ứng viên bất biến, cập nhật pin và
lockfile liên quan, kiểm chứng tương thích và tích hợp, xác minh artifact rồi
kích hoạt đường cơ sở. Dùng lần chạy hosted thành công đầu tiên để rà soát
digest của từng nền tảng. Ghi chúng vào cấu hình và kiểm chứng qua một lần
chạy riêng với cùng nguồn đã cố định. Đối chiếu tệp thực thi và biên nhận
phụ thuộc môi trường dựa trên môi trường build đã ghi. Lưu bộ cấu hình đã
đạt, ma trận tương thích và biên nhận artifact. Khi quay lui, dùng các commit,
lockfile, toolchain và artifact đã kiểm chứng trước đó cùng trình đọc định
dạng, dữ liệu hoặc snapshot dự án và điều kiện chuyển đổi tương ứng.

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

Chọn các commit nguồn Manager và Contracts đã duyệt chứa pin cố định.
Dùng checkout điều khiển riêng của Contracts để ghi các commit đó và kết
quả kiểm chứng. Nguồn Contracts được chọn và checkout điều khiển phải có
lockfile consumer đã commit giống nhau. CI hosted kiểm chứng bộ nguồn đã
cố định. Kiểm thử cục bộ dùng đúng phụ thuộc Git Format và worktree consumer
đang chờ commit được ghi riêng.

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
<!-- source-sha256: 6cd5cfca21f191a17afd69815205a463a8d5434fd5fd4a95c45476a449fb9762 -->
