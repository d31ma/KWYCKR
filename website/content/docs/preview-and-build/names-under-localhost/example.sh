# Terminal 1: start the backend on the shop.localhost name
yckr --k serve --host shop.localhost
# Terminal 2: start the frontend on the shop.localhost name
yckr --kw serve --host shop.localhost
# Stop both servers with Ctrl+C in each terminal before you run the production commands.
# Terminal 1: start the production backend
yckr --k serve --production --key-file <file>
# Terminal 2: start the production frontend on the admin.localhost name
yckr --kw start --backend <url> --key-file <file> --host admin.localhost --port 8080
