# Terminal 1: start the backend
yckr --k serve
# Terminal 2: start the frontend
yckr --kw serve
# Stop both servers with Ctrl+C in each terminal before you run the production commands.
# Terminal 1: start the production backend
yckr --k serve --production --key-file <file> --port 8080
# Terminal 2: start the frontend for the built bundle
yckr --kw start --backend <url> --key-file <file>