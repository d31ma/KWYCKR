yckr --kw test
yckr --k test
yckr --kw test --coverage
yckr --kw test --coverage
# Terminal 1: start the backend
yckr --k serve
# Terminal 2: start the frontend
yckr --kw serve
# Stop both servers with Ctrl+C in each terminal before you run the next pair.
# Terminal 1: start the backend once, with TAC_ALLOW_UNTESTED=1 skipping the coverage check for this one run
TAC_ALLOW_UNTESTED=1 yckr --k serve
# Terminal 2: start the frontend once, with TAC_ALLOW_UNTESTED=1 skipping the coverage check for this one run
TAC_ALLOW_UNTESTED=1 yckr --kw serve
