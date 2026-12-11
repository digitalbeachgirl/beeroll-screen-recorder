"""Loudness of a WAV file with Python's own library only. Prints length, peak and average level in dBFS."""
import array
import math
import sys
import wave

with wave.open(sys.argv[1], "rb") as w:
    width, rate, ch, n = w.getsampwidth(), w.getframerate(), w.getnchannels(), w.getnframes()
    raw = w.readframes(n)
if width == 2:
    s = array.array("h", raw); full = 32768.0
elif width == 3:
    s = [int.from_bytes(raw[i:i + 3], "little", signed=True) for i in range(0, len(raw), 3)]; full = 8388608.0
elif width == 4:
    s = array.array("i", raw); full = 2147483648.0
else:
    raise SystemExit(f"sample width {width} not handled")
peak = max((abs(x) for x in s), default=0) / full
rms = math.sqrt(sum(x * x for x in s) / max(len(s), 1)) / full
db = lambda v: f"{20 * math.log10(v):.1f}" if v > 0 else "-inf"
print(f"{n / rate:.1f} s, peak {db(peak)} dBFS, average {db(rms)} dBFS")
