"""Run the three fixed segmentation networks on the CPU without PyTorch."""

import cv2
import numpy as np
import onnxruntime as ort

Y, X = np.mgrid[:256, :256].astype("float32")
COORDS = np.dstack([X / 128 - 1, Y / 128 - 1])


def inputs(f):
    b, g, r, a = (f.astype("float32") / 255).transpose(2, 0, 1)
    gray = (r + g + b) / 3
    return np.stack(
        [
            gray * a,
            (r - b) * 4 * a,
            (g - b) * 5 * a,
            a,
            cv2.GaussianBlur(gray * a, (7, 7), 1.5) - gray * a,
        ],
        -1,
    )


def read_points(heat):
    pts = []
    for channel in heat:
        y, x = np.unravel_index(np.argmax(channel), channel.shape)
        left = max(0, x - 11)
        t = max(0, y - 11)
        w = channel[t : y + 12, left : x + 12] ** 2
        m = cv2.moments(w)
        den = max(m["m00"], 1e-5)
        pts.append((left + m["m10"] / den, t + m["m01"] / den, float(channel[y, x])))
    return np.array(pts)


def networks(directory):
    options = ort.SessionOptions()
    options.intra_op_num_threads = cv2.getNumThreads()
    options.inter_op_num_threads = 1
    options.add_session_config_entry("session.intra_op.allow_spinning", "0")
    for name in ("anchors", "lining", "sleeve"):
        yield ort.InferenceSession(
            str(directory / (name + ".onnx")), sess_options=options, providers=["CPUExecutionProvider"]
        )


def predict(nets, frame):
    features = inputs(cv2.resize(frame, (256, 256), interpolation=cv2.INTER_AREA))
    fields = []
    for net in nets:
        image = features if not fields else np.dstack((features, fields[-1][0].astype("float32") / 255))
        image = np.dstack((image, COORDS))
        tensor = np.ascontiguousarray(image.transpose(2, 0, 1)[None])
        scores = net.run(None, {"features": tensor})[0][0]
        if not fields:
            points = read_points(scores[1:])
        fields.append((scores * 255 + 0.5).astype("uint8"))
    return points, fields[1][0], fields[1][1], fields[2][0]
