yckr --kw bundle
ls dist/web/.tachyon/tac-client.js*
# Terminal 1: start the backend in production mode
yckr --k serve --production --key-file <file>
# Terminal 2: start the frontend server for the built bundle
yckr --kw start --backend <url> --key-file <file> --port 8080
# With both servers still running, check the compressed file from a third terminal:
curl -sI -H 'Accept-Encoding: br' http://127.0.0.1:8080/.tachyon/tac-client.js
curl -sI -H 'Accept-Encoding: br' http://127.0.0.1:8080/.tachyon/tac-client.js
