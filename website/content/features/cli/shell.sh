yckr --kw init my-app --name "My App"
yckr --kw init my-app --realm both --tac ts --yon py --target web,ios --features sockets --yes
yckr --kw add language server go
yckr --kw add target android
yckr --kw add feature topics
# Terminal 1: start the backend
yckr --k serve
# Terminal 2: start the frontend
yckr --kw serve
# Stop both servers with Ctrl+C in each terminal, then run the next pair.
# Terminal 1: start the backend
yckr --k serve
# Terminal 2: start the frontend with a host name
yckr --kw serve --host shop.localhost
yckr --kw bundle
yckr --kw bundle --target macos,ios
yckr --kw bundle --native --target macos
yckr --kw bundle --target android --release
yckr --kw bundle --target ios --device
yckr --kw bundle --target windows --arch arm64
# Stop the servers above with Ctrl+C before you run the production commands.
# Terminal 1: start the production backend
yckr --k serve --production --key-file <file>
# Terminal 2: start the frontend for the built bundle
yckr --kw start --backend <url> --key-file <file>
yckr --kw doctor
yckr --k doctor
yckr --kw doctor --release
yckr --kw test
yckr --k test
yckr --kw test --coverage
yckr --kw test --coverage
yckr --kw types
yckr --kw api freeze
yckr --k handler invoke server/controllers/HomeController.js --route / --method GET
yckr --kw migrate check
yckr --kw migrate fix
yckr --kw migrate fix --write
yckr --kw cache status
yckr --k cache status
yckr --kw cache clean
yckr --k cache clean
