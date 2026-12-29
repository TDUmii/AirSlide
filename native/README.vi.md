# AirSlide Rust 0.2.1 • Windows x64

Giải nén toàn bộ rồi mở airslide.exe. Giữ libmediapipe.dll cùng thư mục. Không cần cài Python, Qt hay OpenCV.

1. Bấm **Mở camera** và chờ hình hiện. Nếu cần đổi camera, tắt camera trước rồi bấm Camera để chọn số 1–4.
2. Xòe ít nhất ba ngón ngoài ngón cái, hướng lòng bàn tay về webcam. Chờ dấu xanh, vuốt ngang khoảng 1/5 chiều rộng hình trong 0,3–0,6 giây. Hạ tay trước khi đưa về. Giữ tay mở thì chờ 0,9 giây. Hạ hoặc khép tay để bắt đầu lượt mới sớm hơn.
3. Xem phản hồi Thử. Vuốt trái theo hình gương để tiến, vuốt phải để lùi. Bấm Đảo hướng nếu cần. Độ nhạy Cao nhận quãng vuốt ngắn hơn.
4. Thu nhỏ AirSlide, vào chế độ trình chiếu PowerPoint hoặc Canva rồi bấm **F8**. Cửa sổ đang ở trước sẽ nhận phím mũi tên. Chỉ bật trong cửa sổ trình chiếu. Không chuyển tab trong cùng cửa sổ khi đang bật.
5. Bấm F8 lần nữa để dừng gửi phím. Nếu chuyển cửa sổ, app sẽ tự ngắt khi phát hiện thay đổi. Quay lại slide và bấm F8 để bật lại. F8 vẫn để webcam hoạt động. Bấm **Tắt camera** hoặc đóng AirSlide để giải phóng webcam.

Nếu F8 đã bị app khác chiếm, đóng app đó rồi mở lại AirSlide. Một số laptop cần Fn + F8. Chạy cả hai app cùng mức quyền. Khi bị bỏ sót cử chỉ nhanh, tắt Tiết kiệm CPU hoặc vuốt chậm hơn. Các tùy chọn chỉ áp dụng đến khi đóng app.

Bản thử nghiệm tập trung vào điều khiển slide bằng một bàn tay. Chưa có khay hệ thống, hiệu chuẩn tự động, lưu cấu hình hoặc giao diện tùy biến như bản Python.

**Quyền riêng tư**. AirSlide không ghi hình hoặc tải khung hình lên mạng. Theo NOTICE của Google, MediaPipe xử lý hình tại máy và có thể gửi số liệu hiệu năng, sử dụng API cho Google. Xem NOTICE trước khi bật camera.

Mã nguồn MIT tại https://github.com/TDUmii/AirSlide . Thư viện MediaPipe 1.5.0 từ PyPI, xem LICENSE-MediaPipe và NOTICE. Mô hình Hand Landmarker đã được nhúng trong EXE từ models/hand_landmarker.task của dự án.
