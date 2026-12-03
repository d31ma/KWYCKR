curl -fsSL https://github.com/d31ma/TACHYON/releases/latest/download/install.sh | sh
yckr --kw init my-app --name "My App"
cd my-app
# Terminal 1: start the backend
yckr --k serve
# Terminal 2: first run cd my-app, then start the frontend
yckr --kw serve