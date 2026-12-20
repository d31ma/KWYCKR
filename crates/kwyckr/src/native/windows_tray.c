__NATIVE_TRAY_SETTINGS__

#if KWYCKR_TRAY
#define KWYCKR_WM_TRAY (WM_APP + 7)
#define KWYCKR_TRAY_OPEN_COMMAND 0x7004
#define KWYCKR_TRAY_QUIT_COMMAND 0x7005
#define KWYCKR_TRAY_ID 1
#define KWYCKR_TRAY_PICTURE_LIMIT 1048576

static NOTIFYICONDATAW g_tray = {0};
static BOOL g_tray_shown = FALSE;
static BOOL g_tray_quitting = FALSE;
static UINT g_tray_restarted = 0;
static BOOL g_tray_icon_loaded = FALSE;

static const char *kwyckr_tray_icon_event(void) {
  return g_tray_icon_loaded ? "tray.icon.loaded" : "tray.icon.missing";
}

static BOOL kwyckr_tray_resource(wchar_t *path, const wchar_t *folder, const wchar_t *file) {
  DWORD length = GetModuleFileNameW(NULL, path, MAX_PATH);
  if (length == 0 || length >= MAX_PATH) return FALSE;
  for (int level = 0; level < 2; level += 1) {
    wchar_t *separator = wcsrchr(path, L'\\');
    if (separator == NULL) return FALSE;
    *separator = L'\0';
  }
  if (wcslen(path) + wcslen(folder) + wcslen(file) >= MAX_PATH) return FALSE;
  return wcscat_s(path, MAX_PATH, folder) == 0 && wcscat_s(path, MAX_PATH, file) == 0;
}

static HICON kwyckr_tray_icon(void) {
  wchar_t path[MAX_PATH];
  if (!kwyckr_tray_resource(path, L"\\resources\\", KWYCKR_TRAY_ICON_FILE)) return NULL;
  return (HICON)LoadImageW(NULL, path, IMAGE_ICON, GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON), LR_LOADFROMFILE);
}

static HICON kwyckr_tray_picture(const wchar_t *icon) {
  wchar_t path[MAX_PATH];
  if (!kwyckr_tray_resource(path, L"\\resources\\WebBundle\\", icon)) return NULL;
  for (wchar_t *mark = wcschr(path, L'/'); mark != NULL; mark = wcschr(mark, L'/')) *mark = L'\\';
  HANDLE file = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
  if (file == INVALID_HANDLE_VALUE) return NULL;
  LARGE_INTEGER size = {0};
  HICON picture = NULL;
  BYTE *bytes = GetFileSizeEx(file, &size) && size.QuadPart > 0 && size.QuadPart <= KWYCKR_TRAY_PICTURE_LIMIT ? malloc((size_t)size.QuadPart) : NULL;
  DWORD count = 0;
  if (bytes != NULL && ReadFile(file, bytes, (DWORD)size.QuadPart, &count, NULL) && count == (DWORD)size.QuadPart) {
    picture = CreateIconFromResourceEx(bytes, count, TRUE, 0x00030000, GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON), LR_DEFAULTCOLOR);
  }
  free(bytes);
  CloseHandle(file);
  return picture;
}

static void kwyckr_tray_add(void) {
  g_tray_shown = Shell_NotifyIconW(NIM_ADD, &g_tray);
  if (!g_tray_shown) return;
  g_tray.uVersion = NOTIFYICON_VERSION_4;
  Shell_NotifyIconW(NIM_SETVERSION, &g_tray);
}

static const char *kwyckr_tray_changed(void) {
  if (g_tray_shown) Shell_NotifyIconW(NIM_MODIFY, &g_tray);
  return "{\"ok\":true}";
}

static const char *kwyckr_tray_change_icon(const wchar_t *icon) {
  HICON picture = kwyckr_tray_picture(icon);
  if (picture == NULL) return "{\"error\":\"icon\"}";
  HICON previous = g_tray_icon_loaded ? g_tray.hIcon : NULL;
  g_tray.hIcon = picture;
  g_tray_icon_loaded = TRUE;
  const char *answer = kwyckr_tray_changed();
  if (previous != NULL) DestroyIcon(previous);
  return answer;
}

static const char *kwyckr_tray_change(const char *part, const wchar_t *value) {
  if (strcmp(part, "title") == 0) return "{\"error\":\"title\"}";
  if (strcmp(part, "icon") == 0) return kwyckr_tray_change_icon(value);
  if (strcmp(part, "tooltip") != 0 || wcslen(value) >= ARRAYSIZE(g_tray.szTip)) return "{\"error\":\"unsupported\"}";
  wcscpy_s(g_tray.szTip, ARRAYSIZE(g_tray.szTip), value);
  return kwyckr_tray_changed();
}

static void kwyckr_tray_install(HWND window) {
  g_tray_restarted = RegisterWindowMessageW(L"TaskbarCreated");
  g_tray.cbSize = sizeof(g_tray);
  g_tray.hWnd = window;
  g_tray.uID = KWYCKR_TRAY_ID;
  g_tray.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE | NIF_SHOWTIP;
  g_tray.uCallbackMessage = KWYCKR_WM_TRAY;
  if (!g_tray_icon_loaded) g_tray.hIcon = kwyckr_tray_icon();
  g_tray_icon_loaded = g_tray.hIcon != NULL;
  if (g_tray.hIcon == NULL) g_tray.hIcon = LoadIconW(NULL, (LPCWSTR)IDI_APPLICATION);
  if (g_tray.szTip[0] == L'\0' && MultiByteToWideChar(CP_UTF8, 0, KWYCKR_TRAY_TOOLTIP, -1, g_tray.szTip, ARRAYSIZE(g_tray.szTip)) == 0) g_tray.szTip[0] = L'\0';
  kwyckr_tray_add();
}

static void kwyckr_tray_remove(void) {
  if (g_tray_shown) Shell_NotifyIconW(NIM_DELETE, &g_tray);
  g_tray_shown = FALSE;
}

static void kwyckr_tray_show_window(HWND window) {
  ShowWindow(window, IsIconic(window) ? SW_RESTORE : SW_SHOW);
  SetForegroundWindow(window);
}

static void kwyckr_tray_append(HMENU popup, UINT command, const char *label, BOOL enabled) {
  wchar_t text[KWYCKR_MENU_TEXT_LIMIT];
  if (MultiByteToWideChar(CP_UTF8, 0, label, -1, text, KWYCKR_MENU_TEXT_LIMIT) == 0) text[0] = L'\0';
  AppendMenuW(popup, MF_STRING | (enabled ? MF_ENABLED : MF_GRAYED), command, text);
}

static void kwyckr_tray_menu(HWND window) {
  HMENU popup = CreatePopupMenu();
  kwyckr_tray_append(popup, KWYCKR_TRAY_OPEN_COMMAND, KWYCKR_TRAY_OPEN_LABEL, TRUE);
  BOOL declared = FALSE;
  for (int index = 0; index < KWYCKR_MENU_ITEM_COUNT && index < KWYCKR_MENU_LIMIT; index += 1) {
    const KwyckrMenuItem *item = &KWYCKR_MENU_ITEMS[index];
    if (item->group != KWYCKR_MENU_TRAY) continue;
    if (!declared) AppendMenuW(popup, MF_SEPARATOR, 0, NULL);
    declared = TRUE;
    kwyckr_tray_append(popup, (UINT)(KWYCKR_MENU_FIRST_COMMAND + index), item->label, kwyckr_menu_enabled(item));
  }
  AppendMenuW(popup, MF_SEPARATOR, 0, NULL);
  kwyckr_tray_append(popup, KWYCKR_TRAY_QUIT_COMMAND, KWYCKR_TRAY_QUIT_LABEL, TRUE);
  POINT cursor;
  GetCursorPos(&cursor);
  SetForegroundWindow(window);
  TrackPopupMenuEx(popup, TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, cursor.x, cursor.y, window, NULL);
  PostMessageW(window, WM_NULL, 0, 0);
  DestroyMenu(popup);
}

static BOOL kwyckr_tray_message(HWND window, UINT message, WPARAM wparam, LPARAM lparam) {
  (void)wparam;
  if (g_tray_restarted != 0 && message == g_tray_restarted) {
    Shell_NotifyIconW(NIM_DELETE, &g_tray);
    kwyckr_tray_add();
    return TRUE;
  }
  if (message != KWYCKR_WM_TRAY) return FALSE;
  UINT event = LOWORD(lparam);
  if (event == NIN_SELECT || event == NIN_KEYSELECT) kwyckr_tray_show_window(window);
  else if (event == WM_CONTEXTMENU) kwyckr_tray_menu(window);
  return TRUE;
}

static BOOL kwyckr_tray_command(HWND window, UINT command) {
  if (command == KWYCKR_TRAY_OPEN_COMMAND) {
    kwyckr_tray_show_window(window);
    return TRUE;
  }
  if (command == KWYCKR_TRAY_QUIT_COMMAND || command == KWYCKR_MENU_EXIT_COMMAND) {
    g_tray_quitting = TRUE;
    PostMessageW(window, WM_CLOSE, 0, 0);
    return TRUE;
  }
  int index = (int)command - KWYCKR_MENU_FIRST_COMMAND;
  if (index >= 0 && index < KWYCKR_MENU_ITEM_COUNT && KWYCKR_MENU_ITEMS[index].group == KWYCKR_MENU_TRAY &&
      KWYCKR_MENU_ITEMS[index].route != NULL) kwyckr_tray_show_window(window);
  return FALSE;
}

static BOOL kwyckr_tray_hides_window(HWND window) {
#if KWYCKR_TRAY_CLOSE_HIDES
  if (!g_tray_shown || g_tray_quitting) return FALSE;
  ShowWindow(window, SW_HIDE);
  return TRUE;
#else
  (void)window;
  return FALSE;
#endif
}
#else
static const char *kwyckr_tray_change(const char *part, const wchar_t *value) {
  (void)part;
  (void)value;
  return "{\"error\":\"undeclared\"}";
}

static void kwyckr_tray_install(HWND window) {
  (void)window;
}

static const char *kwyckr_tray_icon_event(void) {
  return NULL;
}

static void kwyckr_tray_remove(void) {}

static BOOL kwyckr_tray_message(HWND window, UINT message, WPARAM wparam, LPARAM lparam) {
  (void)window;
  (void)message;
  (void)wparam;
  (void)lparam;
  return FALSE;
}

static BOOL kwyckr_tray_command(HWND window, UINT command) {
  (void)window;
  (void)command;
  return FALSE;
}

static BOOL kwyckr_tray_hides_window(HWND window) {
  (void)window;
  return FALSE;
}
#endif
