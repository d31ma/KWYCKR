# Terminal 1: start the production backend, with Node as the JavaScript runtime
TAC_DIST_PATH=dist/web \
YON_JAVASCRIPT_RUNTIME=node \
  yckr --k serve --production --key-file <file> --port 8080
# Terminal 2: start the frontend for the built bundle
yckr --kw start --backend <url> --key-file <file>