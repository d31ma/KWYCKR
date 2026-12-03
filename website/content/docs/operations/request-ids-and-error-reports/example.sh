# Terminal 1: start the backend and print diagnostics as JSON
yckr --k serve --diagnostic-format json
# Terminal 2: start the frontend and print diagnostics as JSON
yckr --kw serve --diagnostic-format json
# Stop both servers with Ctrl+C in each terminal before you run these checks.
yckr --kw doctor
yckr --k doctor
