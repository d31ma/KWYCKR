yckr --kw test
yckr --k test
yckr --kw test --coverage
# Terminal 1: start the backend
yckr --k serve
# Terminal 2: start the frontend
yckr --kw serve
# Stop both servers with Ctrl+C in each terminal before you run the next pair.
# Terminal 1: start the backend
yckr --k serve
# Terminal 2: start the frontend preview once, with --allow-untested skipping the coverage check for this one run
yckr --kw preview --allow-untested
