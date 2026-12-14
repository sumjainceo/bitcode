#!/usr/bin/env bash
# Assembles the README film from three Higgsfield (Seedance 2.5) shots.
#   v1.mp4  encryption cube   v2.mp4  anchored stone   v0.mp4  wordmark
# Usage: scripts/media/film.sh <dir-with-shots>
set -euo pipefail
cd "$1"
FONT=$(fc-match -f '%{file}' "Fira Sans:bold")
MONO=$(fc-match -f '%{file}' "DejaVu Sans Mono")
cap(){ echo "drawtext=fontfile=$6:text='$1':x=72:y=$4:fontsize=$5:fontcolor=white:alpha='if(lt(t,$2),0,if(lt(t,$2+0.6),(t-$2)/0.6,if(lt(t,$3-0.6),1,if(lt(t,$3),($3-t)/0.6,0))))'"; }
A="[0:v]scale=1920:824,setsar=1,fps=30,$(cap 'BCIP-1   BALANCES ENCRYPTED TO BITCOIN KEYS' 0.6 5.6 720 30 "$FONT"),$(cap 'C = ( r·G ,  m·G + r·P )' 1.2 5.6 762 24 "$MONO")[a]"
B="[1:v]scale=1920:824,setsar=1,fps=30,$(cap 'BCIP-3   ISSUANCE ANCHORED TO BITCOIN' 0.6 5.6 720 30 "$FONT"),$(cap 'OP_RETURN  BTCD | 01 | epoch | merkle root' 1.2 5.6 762 24 "$MONO")[b]"
C="[2:v]scale=1920:824,setsar=1,fps=30,drawtext=fontfile=$FONT:text='Solana tokens, encrypted to Bitcoin keys.':x=(w-tw)/2:y=740:fontsize=34:fontcolor=white:alpha='if(lt(t,4),0,if(lt(t,5),t-4,1))'[c]"
ffmpeg -y -i v1.mp4 -i v2.mp4 -i v0.mp4 -filter_complex \
  "$A;$B;$C;[a][b]xfade=transition=fade:duration=0.6:offset=5.4[ab];[ab][c]xfade=transition=fade:duration=0.6:offset=10.8,fade=t=out:st=18.2:d=0.6[v];[0:a][1:a]acrossfade=d=0.6[x];[x][2:a]acrossfade=d=0.6,afade=t=out:st=18.2:d=0.6[au]" \
  -map "[v]" -map "[au]" -c:v libx264 -preset veryfast -crf 20 -pix_fmt yuv420p -c:a aac -b:a 160k -movflags +faststart film.part.mp4
mv film.part.mp4 bitcode-film.mp4
ffmpeg -y -i bitcode-film.mp4 -vf "fps=15,scale=1100:-1:flags=lanczos" -c:v libwebp_anim -q:v 62 -compression_level 6 -loop 0 -an bitcode-film.webp
