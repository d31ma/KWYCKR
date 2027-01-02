#define KWYCKR_WM_PAGE_MESSAGE (WM_APP + 3)
#define KWYCKR_PAGE_MESSAGE_LIMIT 256

static wchar_t *g_page_messages[KWYCKR_PAGE_MESSAGE_LIMIT];
static int g_page_message_first = 0;
static int g_page_message_count = 0;
static BOOL g_page_messages_running = FALSE;
static BOOL g_page_resume_held = FALSE;

static BOOL kwyckr_page_busy(void) { return g_page_messages_running || kwyckr_file_picker_busy(); }

static void kwyckr_page_message_hold(const wchar_t *message) {
  if (g_window == NULL || g_page_message_count == KWYCKR_PAGE_MESSAGE_LIMIT) return;
  wchar_t *copy = _wcsdup(message);
  if (copy == NULL) return;
  g_page_messages[(g_page_message_first + g_page_message_count) % KWYCKR_PAGE_MESSAGE_LIMIT] = copy;
  g_page_message_count++;
  PostMessageW(g_window, KWYCKR_WM_PAGE_MESSAGE, 0, 0);
}

static void kwyckr_page_messages_resume(void) {
  if (kwyckr_page_busy() || g_window == NULL) return;
  if (g_page_message_count > 0) PostMessageW(g_window, KWYCKR_WM_PAGE_MESSAGE, 0, 0);
  if (g_page_resume_held) { g_page_resume_held = FALSE; PostMessageW(g_window, KWYCKR_WM_RESUME, 0, 0); }
}

static void kwyckr_page_messages_run(void) {
  if (kwyckr_page_busy()) return;
  g_page_messages_running = TRUE;
  while (g_page_message_count > 0) {
    wchar_t *message = g_page_messages[g_page_message_first];
    g_page_message_first = (g_page_message_first + 1) % KWYCKR_PAGE_MESSAGE_LIMIT;
    g_page_message_count--;
    kwyckr_on_message(message);
    free(message);
  }
  g_page_messages_running = FALSE;
  kwyckr_page_messages_resume();
}

static BOOL kwyckr_page_resume_waits(void) {
  BOOL busy = kwyckr_page_busy();
  if (busy) g_page_resume_held = TRUE;
  return busy;
}

static void kwyckr_page_messages_clear(void) {
  while (g_page_message_count > 0) {
    free(g_page_messages[g_page_message_first]);
    g_page_message_first = (g_page_message_first + 1) % KWYCKR_PAGE_MESSAGE_LIMIT;
    g_page_message_count--;
  }
}
