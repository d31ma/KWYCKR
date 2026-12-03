yckr --kw bundle --target all
# Terminal 1: start the backend
yckr --k serve
# Terminal 2: start the preview for the web target
yckr --kw preview --target web
# Terminal 3: start the preview for the macOS target
yckr --kw preview --target macos
# Stop each server with Ctrl+C in its terminal before you run the commands below.
TAC_BUILD_JOBS=1 yckr --kw bundle
yckr --kw cache status
yckr --k cache status
yckr --kw bundle --target windows --arch arm64
yckr --kw bundle --target windows --arch x64
yckr --kw bundle --target macos --arch universal
yckr --kw bundle --target ios --device
yckr --kw bundle --target ios --release
