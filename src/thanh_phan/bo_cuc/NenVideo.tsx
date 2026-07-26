import { useEffect, useRef } from "react";

export function NenVideo() {
  const videoRef = useRef<HTMLVideoElement>(null);

  useEffect(() => {
    function capNhatTrangThaiVideo() {
      const video = videoRef.current;

      if (!video) {
        return;
      }

      // Dừng video khi tool bị thu nhỏ hoặc không còn hiển thị,
      // giúp giảm sử dụng GPU và pin.
      if (document.hidden) {
        video.pause();
      } else {
        void video.play().catch(() => {
          // Trình duyệt có thể tạm chặn autoplay.
        });
      }
    }

    document.addEventListener(
      "visibilitychange",
      capNhatTrangThaiVideo,
    );

    capNhatTrangThaiVideo();

    return () => {
      document.removeEventListener(
        "visibilitychange",
        capNhatTrangThaiVideo,
      );
    };
  }, []);

  return (
    <div className="nen-video-app" aria-hidden="true">
      <video
        ref={videoRef}
        autoPlay
        muted
        loop
        playsInline
        preload="auto"
        tabIndex={-1}
      >
        <source
          src="/video/nen-chuyen-dong.mp4"
          type="video/mp4"
        />
      </video>

      <div className="lop-phu-nen-video" />
    </div>
  );
}