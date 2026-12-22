__NATIVE_TRAY_SETTINGS__

#if KWYCKR_TRAY_COUNT
#define KWYCKR_WM_TRAY (WM_APP + 7)
#define KWYCKR_TRAY_OPEN_COMMAND 0x7004
#define KWYCKR_TRAY_QUIT_COMMAND 0x7005
#define KWYCKR_TRAY_FIRST_ID 1
#define KWYCKR_TRAY_WIDE_ID 65
#define KWYCKR_TRAY_PICTURE_LIMIT 1048576

typedef struct {
  NOTIFYICONDATAW data;
  BOOL shown;
  BOOL hidden;
  BOOL icon_loaded;
} KwyckrTray;

static KwyckrTray g_trays[KWYCKR_TRAY_COUNT] = {0};
static BOOL g_tray_quitting = FALSE;
static UINT g_tray_restarted = 0;

static const char *kwyckr_tray_icon_event(void) {
  for (int index = 0; index < KWYCKR_TRAY_COUNT; index += 1) {
    if (!g_trays[index].icon_loaded) return "tray.icon.missing";
  }
  return "tray.icon.loaded";
}

static BOOL kwyckr_tray_on_screen(void) {
  for (int index = 0; index < KWYCKR_TRAY_COUNT; index += 1) {
    if (g_trays[index].shown) return TRUE;
  }
  return FALSE;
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

static HICON kwyckr_tray_icon(const wchar_t *file) {
  wchar_t path[MAX_PATH];
  if (!kwyckr_tray_resource(path, L"\\resources\\", file)) return NULL;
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

static void kwyckr_tray_add(KwyckrTray *tray) {
  if (tray->hidden || tray->data.hWnd == NULL) return;
  tray->shown = Shell_NotifyIconW(NIM_ADD, &tray->data);
  if (!tray->shown) return;
  tray->data.uVersion = NOTIFYICON_VERSION_4;
  Shell_NotifyIconW(NIM_SETVERSION, &tray->data);
}

static void kwyckr_tray_take_away(KwyckrTray *tray) {
  if (tray->shown) Shell_NotifyIconW(NIM_DELETE, &tray->data);
  tray->shown = FALSE;
}

static const char *kwyckr_tray_changed(KwyckrTray *tray) {
  if (tray->shown) Shell_NotifyIconW(NIM_MODIFY, &tray->data);
  return "{\"ok\":true}";
}

static const char *kwyckr_tray_change_icon(KwyckrTray *tray, const wchar_t *icon) {
  HICON picture = kwyckr_tray_picture(icon);
  if (picture == NULL) return "{\"error\":\"icon\"}";
  HICON previous = tray->icon_loaded ? tray->data.hIcon : NULL;
  tray->data.hIcon = picture;
  tray->icon_loaded = TRUE;
  const char *answer = kwyckr_tray_changed(tray);
  if (previous != NULL) DestroyIcon(previous);
  return answer;
}

static const char *kwyckr_tray_change_visible(KwyckrTray *tray, BOOL visible) {
  tray->hidden = !visible;
  if (!visible) kwyckr_tray_take_away(tray);
  else if (!tray->shown) kwyckr_tray_add(tray);
  return "{\"ok\":true}";
}

static const char *kwyckr_tray_change_item(KwyckrTray *tray, const char *part, const wchar_t *value) {
  if (strcmp(part, "title") == 0 || strcmp(part, "runs") == 0 || strcmp(part, "width") == 0) return "{\"error\":\"title\"}";
  if (strcmp(part, "icon") == 0) return kwyckr_tray_change_icon(tray, value);
  if (strcmp(part, "visible") == 0) return kwyckr_tray_change_visible(tray, wcscmp(value, L"true") == 0);
  if (strcmp(part, "tooltip") != 0 || wcslen(value) >= ARRAYSIZE(tray->data.szTip)) return "{\"error\":\"unsupported\"}";
  wcscpy_s(tray->data.szTip, ARRAYSIZE(tray->data.szTip), value);
  return kwyckr_tray_changed(tray);
}

static BOOL kwyckr_tray_is(int index, const wchar_t *id) {
  wchar_t declared[KWYCKR_TRAY_WIDE_ID];
  if (KWYCKR_TRAY_ITEMS[index].id == NULL) return FALSE;
  if (MultiByteToWideChar(CP_UTF8, 0, KWYCKR_TRAY_ITEMS[index].id, -1, declared, KWYCKR_TRAY_WIDE_ID) == 0) return FALSE;
  return wcscmp(declared, id) == 0;
}

static const char *kwyckr_tray_change(const char *part, const wchar_t *id, const wchar_t *value) {
  if (id == NULL) return KWYCKR_TRAY_COUNT == 1 ? kwyckr_tray_change_item(&g_trays[0], part, value) : "{\"error\":\"unnamed\"}";
  for (int index = 0; index < KWYCKR_TRAY_COUNT; index += 1) {
    if (kwyckr_tray_is(index, id)) return kwyckr_tray_change_item(&g_trays[index], part, value);
  }
  return "{\"error\":\"unknown\"}";
}

static void kwyckr_tray_install_item(HWND window, int index) {
  KwyckrTray *tray = &g_trays[index];
  const KwyckrTraySetting *setting = &KWYCKR_TRAY_ITEMS[index];
  tray->data.cbSize = sizeof(tray->data);
  tray->data.hWnd = window;
  tray->data.uID = (UINT)(KWYCKR_TRAY_FIRST_ID + index);
  tray->data.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE | NIF_SHOWTIP;
  tray->data.uCallbackMessage = KWYCKR_WM_TRAY;
  if (!tray->icon_loaded) tray->data.hIcon = kwyckr_tray_icon(setting->icon_file);
  tray->icon_loaded = tray->data.hIcon != NULL;
  if (tray->data.hIcon == NULL) tray->data.hIcon = LoadIconW(NULL, (LPCWSTR)IDI_APPLICATION);
  if (tray->data.szTip[0] == L'\0' && MultiByteToWideChar(CP_UTF8, 0, setting->tooltip, -1, tray->data.szTip, ARRAYSIZE(tray->data.szTip)) == 0) tray->data.szTip[0] = L'\0';
  kwyckr_tray_add(tray);
}

static void kwyckr_tray_install(HWND window) {
  g_tray_restarted = RegisterWindowMessageW(L"TaskbarCreated");
  for (int index = 0; index < KWYCKR_TRAY_COUNT; index += 1) kwyckr_tray_install_item(window, index);
}

static void kwyckr_tray_remove(void) {
  for (int index = 0; index < KWYCKR_TRAY_COUNT; index += 1) kwyckr_tray_take_away(&g_trays[index]);
}

static void kwyckr_tray_return(void) {
  for (int index = 0; index < KWYCKR_TRAY_COUNT; index += 1) {
    if (!g_trays[index].hidden) Shell_NotifyIconW(NIM_DELETE, &g_trays[index].data);
    kwyckr_tray_add(&g_trays[index]);
  }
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

static void kwyckr_tray_menu(HWND window, const KwyckrTraySetting *setting) {
  HMENU popup = CreatePopupMenu();
  kwyckr_tray_append(popup, KWYCKR_TRAY_OPEN_COMMAND, KWYCKR_TRAY_OPEN_LABEL, TRUE);
  if (setting->count > 0) AppendMenuW(popup, MF_SEPARATOR, 0, NULL);
  for (int index = setting->first; index < setting->first + setting->count && index < KWYCKR_MENU_LIMIT; index += 1) {
    const KwyckrMenuItem *item = &KWYCKR_MENU_ITEMS[index];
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
    kwyckr_tray_return();
    return TRUE;
  }
  if (message != KWYCKR_WM_TRAY) return FALSE;
  UINT event = LOWORD(lparam);
  int index = (int)HIWORD(lparam) - KWYCKR_TRAY_FIRST_ID;
  if (event == NIN_SELECT || event == NIN_KEYSELECT) kwyckr_tray_show_window(window);
  else if (event == WM_CONTEXTMENU && index >= 0 && index < KWYCKR_TRAY_COUNT) kwyckr_tray_menu(window, &KWYCKR_TRAY_ITEMS[index]);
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
  if (!kwyckr_tray_on_screen() || g_tray_quitting) return FALSE;
  ShowWindow(window, SW_HIDE);
  return TRUE;
#else
  (void)window;
  return FALSE;
#endif
}
#else
static const char *kwyckr_tray_change(const char *part, const wchar_t *id, const wchar_t *value) {
  (void)part;
  (void)id;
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
