#!/bin/bash
# 로고 목소리 (US-118, D114): 가족 녹음에서 게임에 쓸 다섯 조각만 잘라 낸다. 모두 이 PC 안에서 ffmpeg로만 한다.
# 원본 녹음은 art/voice/ (.gitignore, 공개 저장소에 올리지 않는다).
# 사용: bash art/sounds-synth/make_logo_voice.sh <원본 녹음 파일>  (프로젝트 폴더에서)
# 결과: wav 모노 22.05kHz 16비트 (효과음과 같은 형식), 녹음 파일 안의 정보(메타데이터)는 모두 지운다.
set -euo pipefail
SRC="${1:?원본 녹음 파일 경로를 넣어 주세요}"
OUT=game/assets/sounds/voice
mkdir -p "$OUT"
cut() { # 파일이름 시작초 끝초 크기(dB)
  local len
  len=$(awk -v a="$2" -v b="$3" 'BEGIN { printf "%.3f", b - a }')
  # 낮은 웅웅거림 자르기 -> 크기 맞추기 -> 튀는 곳 누르기(-4dB) -> 앞뒤 짧은 페이드
  ffmpeg -y -v error -i "$SRC" -vn \
    -af "atrim=$2:$3,asetpts=PTS-STARTPTS,highpass=f=120,volume=$4dB,alimiter=limit=0.63:attack=2:release=40:level=false,afade=t=in:d=0.008,afade=t=out:st=$(awk -v l="$len" 'BEGIN { printf "%.3f", l - 0.03 }'):d=0.03" \
    -map_metadata -1 -map_chapters -1 -fflags +bitexact -flags:a +bitexact \
    -ac 1 -ar 22050 -c:a pcm_s16le "$OUT/$1"
}
cut logo_1.wav         4.070 4.720  11.5
cut logo_2.wav         4.755 5.165  12.5
cut logo_3.wav         5.165 5.500  5.0
cut logo_hey.wav       5.555 6.370 5.5
cut logo_lucky_mis.wav 6.745 8.470 3.0
