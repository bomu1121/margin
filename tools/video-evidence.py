import json
import sys
from pathlib import Path

import cv2
from rapidocr_onnxruntime import RapidOCR
from scenedetect import AdaptiveDetector, SceneManager, open_video
from scenedetect.scene_manager import save_images


def fixed_frames(video_path: str, out_dir: Path, interval: int = 5, limit: int = 80):
    cap = cv2.VideoCapture(video_path)
    fps = cap.get(cv2.CAP_PROP_FPS) or 25
    total = int(cap.get(cv2.CAP_PROP_FRAME_COUNT) or 0)
    duration = total / fps if fps else 0
    out = []
    t = 0.0
    while t < duration and len(out) < limit:
        cap.set(cv2.CAP_PROP_POS_MSEC, t * 1000)
        ok, frame = cap.read()
        if ok:
            p = out_dir / f"fixed-{len(out)+1:04d}.jpg"
            cv2.imwrite(str(p), frame)
            out.append((t, p))
        t += interval
    cap.release()
    return out


def main():
    video_path = sys.argv[1]
    out_json = Path(sys.argv[2])
    out_dir = out_json.parent / (out_json.stem + "-frames")
    out_dir.mkdir(parents=True, exist_ok=True)
    video = open_video(video_path)
    manager = SceneManager()
    manager.add_detector(AdaptiveDetector())
    manager.detect_scenes(video)
    scenes = manager.get_scene_list()
    frame_map = save_images(
        scenes, video, num_images=1, output_dir=out_dir,
        image_name_template="$SCENE_NUMBER", image_extension="jpg",
        show_progress=False,
    ) if scenes else {}
    frames = []
    for scene_index, paths in frame_map.items():
        if not paths:
            continue
        scene = scenes[min(scene_index, len(scenes) - 1)]
        frame_path = Path(paths[0])
        if not frame_path.is_absolute():
            frame_path = out_dir / frame_path
        frames.append((scene[0].get_seconds(), frame_path))
    if not frames:
        frames = fixed_frames(video_path, out_dir)
    engine = RapidOCR()
    rows = []
    for seconds, path in frames[:80]:
        result, _ = engine(str(path))
        lines = []
        if result:
            for _, text, score in result:
                text = (text or "").strip()
                if text and score >= 0.25 and text not in lines:
                    lines.append(text)
        rows.append({
            "seconds": round(seconds, 1),
            "image": str(path),
            "text": "\n".join(lines),
            "scene": True,
        })
    out_json.write_text(json.dumps({
        "video": video_path,
        "duration": video.duration.get_seconds() if video.duration else None,
        "scenes": len(scenes),
        "frames": rows,
        "engine": "PySceneDetect 0.7.3 + RapidOCR",
    }, ensure_ascii=False, indent=2), encoding="utf-8")
    print(json.dumps({"frames": len(rows), "scenes": len(scenes), "out": str(out_json)}))


if __name__ == "__main__":
    main()
