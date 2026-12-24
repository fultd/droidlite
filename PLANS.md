# DroidLite cho macOS

Mục tiêu là mở một thiết bị Android có thể nhận APK, chạy và debug từ Android Studio. Ưu tiên giảm RAM, CPU và số điểm ảnh trên Mac Apple Silicon.

## Kiến trúc

Rust quản lý cấu hình và vòng đời máy ảo qua CLI, không cần dịch vụ nền hay thư viện ngoài. Android Emulator của SDK đảm nhiệm ảo hóa, hiển thị và cung cấp adbd. Android Studio dùng Gradle để build và ADB để triển khai. Viết mới CPU, GPU và driver Android nằm ngoài phạm vi bản đầu.

## Các bước và tiêu chí nghiệm thu

1. Tạo AVD DroidLite độc lập bằng avdmanager với ảnh cùng kiến trúc CPU. Không ghi đè AVD có sẵn.
2. Bắt đầu với 2 vCPU, 1536 MiB RAM yêu cầu, 720 × 1280, 320 dpi. Tắt âm thanh, camera, khung máy và snapshot. Hỗ trợ chạy ẩn khi test tự động.
3. Kiểm tra bản release, test cấu hình và xác nhận thiết bị ở trạng thái device với sys.boot_completed bằng 1.
4. Build APK thử, cài qua ADB, mở Activity và kiểm tra tiến trình. Trong Android Studio chọn thiết bị đang chạy, thử Run, Debug và instrumentation test của dự án.
5. Đo RAM thực tế, thời gian boot và độ ổn định khi chạy app. So sánh với ảnh AOSP cùng API nếu có. Chỉ hạ tiếp cấu hình khi app và test vẫn chạy ổn định. RAM cấp cho Android khác tổng bộ nhớ macOS dùng cho emulator.

## Yêu cầu kéo thả từ Finder vào DroidLite

Người dùng có thể kéo một hoặc nhiều tệp từ Finder và thả trực tiếp vào cửa sổ máy ảo đang chạy. Tính năng này chỉ áp dụng khi có giao diện. Ưu tiên kiểm thử khả năng kéo thả sẵn có của Android Emulator trước khi bổ sung xử lý bằng Rust và ADB.

| Loại tệp | Hành vi mong muốn | Tiêu chí nghiệm thu |
| --- | --- | --- |
| APK | Cài ứng dụng lên đúng máy ảo nhận tệp. | APK hợp lệ cài thành công và mở được ứng dụng. APK lỗi hoặc không tương thích có thông báo nêu nguyên nhân. |
| Tệp thông thường | Sao chép vào `/sdcard/Download/`, giữ tên và phần mở rộng. | Tìm thấy tệp trong mục Tải xuống của ứng dụng Files và xác nhận nội dung trùng với bản gốc. |
| Ảnh, video, âm thanh | Sao chép vào thư mục dùng chung tương ứng `Pictures/`, `Movies/` hoặc `Music/` và cập nhật MediaStore. | Ứng dụng có quyền đọc media tìm thấy và mở được ảnh, video, tệp âm thanh mà không cần khởi động lại Android. |

Kiểm thử thêm khi thả cùng lúc nhiều loại tệp, tên chứa dấu tiếng Việt hoặc khoảng trắng, tệp trùng tên và thiết bị hết dung lượng. Báo kết quả cho từng tệp, không tự ghi đè dữ liệu có sẵn và giữ nguyên bản gốc trên Mac. Khi nhiều máy ảo đang chạy, xác nhận chỉ máy nhận thao tác thả có thay đổi.

## Kết quả trên Mac arm64

- Đã build release, chạy cargo test và Clippy. AVD riêng dùng ảnh Android 37.0 ARM64 Google Play 16 KB có sẵn.
- hardware-qemu.ini ghi nhận 2 vCPU, 720 × 1280, 320 dpi và 2048 MiB RAM dù yêu cầu 1536 MiB. Chưa xác định mức thấp nhất trên ảnh khác.
- ADB báo emulator-5554 là DroidLite, trạng thái device và sys.boot_completed=1. APK thử dev.droidlite.smoke build bằng SDK Build Tools, cài thành công, Activity mở với Status ok trong 2296 ms và có PID. Đây là thời gian mở app.
- Còn kiểm tra trực tiếp Run, Debug và instrumentation test trong Android Studio với dự án thực tế. Chưa đo tài nguyên khi máy ổn định hay so sánh với AOSP.
- Chưa kiểm thử kéo thả từ Finder. Kết quả cài APK ở trên chỉ xác nhận đường cài qua ADB.

## Tối ưu hiệu năng trên Apple M1

Bản mới dùng GPU host và 4 vCPU khi chạy qua CLI. Giữ 720 × 1280, 320 dpi và RAM thực tế 2048 MiB. Bản cũ dùng auto đã chuyển sang lavapipe do áp lực bộ nhớ. Đã xác nhận log bản mới chọn Apple M1.

Đo bằng dumpsys gfxinfo com.android.settings sau khi đặt lại bộ đếm, cuộn lên xuống 3 lần mỗi chiều, mỗi lần vuốt 400 ms và nghỉ 1 giây.

| Cấu hình | Khung hình giật | P95 | P99 |
| --- | --- | --- | --- |
| lavapipe, 2 vCPU | 67/285 (23,51%) | 44 ms | 77 ms |
| Apple M1, 4 vCPU | 17/312 (5,45%) | 19 ms | 32 ms |

Mỗi cấu hình đo một lượt. Kết quả phản ánh cả hai thay đổi đồng thời và có thể khác khi chạy app khác. Cần đo lại với ứng dụng thực tế khi Gradle đang build.

## Chế độ lean

Đã áp dụng trên DroidLite và xác nhận 10 gói bị tắt. DonorHub, Play Services, Play Store, Chrome và Files vẫn bật. Màn hình chính hoạt động và ADB kết nối bình thường.

Đo lại trước và sau trong cùng phiên, cuộn Settings 6 lần với tọa độ điều chỉnh theo tỷ lệ màn hình. Khung hình giật từ 24/300 (8%) xuống 19/363 (5,23%), P99 từ 40 xuống 24 ms. RSS tiến trình Mac ở hai thời điểm trên màn hình chính lần lượt là 1022016 và 852096 KiB. MemAvailable trong Android từ 796624 xuống 740848 KiB. Đây là các mẫu tức thời, cần đo nhiều lần để kết luận về RAM. Chưa thử restore trên thiết bị.
