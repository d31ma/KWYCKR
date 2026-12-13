typedef bool (*KwyckrMenuCall)(const char *);

#define KWYCKR_MENU_CLOSE_COMMAND 0x7000
#define KWYCKR_MENU_EXIT_COMMAND 0x7001
#define KWYCKR_MENU_MINIMIZE_COMMAND 0x7002
#define KWYCKR_MENU_MAXIMIZE_COMMAND 0x7003
#define KWYCKR_MENU_EDIT_COMMAND 0x7010
#define KWYCKR_MENU_EDIT_COUNT 6
#define KWYCKR_MENU_FIRST_COMMAND 0x7100
#define KWYCKR_MENU_TEXT_LIMIT 320

static KwyckrMenuCall g_menu_perform = NULL;
static KwyckrMenuCall g_menu_ready = NULL;
static HACCEL g_menu_accelerators = NULL;
static BOOL kwyckr_tray_command(HWND window, UINT command);

__NATIVE_MENU_ITEMS__

static void kwyckr_menus_bind(HMODULE library) {
  g_menu_perform = (KwyckrMenuCall)(void (*)(void))GetProcAddress(library, "tac_native_menu_action");
  g_menu_ready = (KwyckrMenuCall)(void (*)(void))GetProcAddress(library, "tac_native_menu_ready");
}

static BOOL kwyckr_menu_enabled(const KwyckrMenuItem *item) {
  if (item->route != NULL) return kwyckr_menu_window_open();
  if (g_menu_perform == NULL) return FALSE;
  if (item->event[0] == '\0') return TRUE;
  return g_menu_ready != NULL && kwyckr_menu_page_shown() && g_menu_ready(item->event);
}

static WORD kwyckr_menu_key(const KwyckrMenuItem *item) {
  return (WORD)toupper((unsigned char)item->key);
}

static void kwyckr_menu_text(const KwyckrMenuItem *item, wchar_t *text) {
  char narrow[KWYCKR_MENU_TEXT_LIMIT];
  if (item->key == 0) snprintf(narrow, sizeof(narrow), "%s", item->label);
  else snprintf(narrow, sizeof(narrow), "%s\t%s%s%s%c", item->label,
                (item->modifiers & KWYCKR_MENU_PRIMARY) ? "Ctrl+" : "",
                (item->modifiers & KWYCKR_MENU_ALT) ? "Alt+" : "",
                (item->modifiers & KWYCKR_MENU_SHIFT) ? "Shift+" : "", (char)kwyckr_menu_key(item));
  if (MultiByteToWideChar(CP_UTF8, 0, narrow, -1, text, KWYCKR_MENU_TEXT_LIMIT) == 0) text[0] = L'\0';
}

static HMENU kwyckr_menu_popup(int group) {
  HMENU popup = CreatePopupMenu();
  wchar_t text[KWYCKR_MENU_TEXT_LIMIT];
  for (int index = 0; index < KWYCKR_MENU_ITEM_COUNT && index < KWYCKR_MENU_LIMIT; index += 1) {
    if (KWYCKR_MENU_ITEMS[index].group != group) continue;
    kwyckr_menu_text(&KWYCKR_MENU_ITEMS[index], text);
    AppendMenuW(popup, MF_STRING, (UINT_PTR)(KWYCKR_MENU_FIRST_COMMAND + index), text);
  }
  return popup;
}

static void kwyckr_menu_group(HMENU bar, int group, const wchar_t *title) {
  HMENU popup = kwyckr_menu_popup(group);
  if (GetMenuItemCount(popup) > 0) AppendMenuW(bar, MF_POPUP, (UINT_PTR)popup, title);
  else DestroyMenu(popup);
}

static const char *kwyckr_menu_edit_command(UINT command) {
  static const char *const commands[KWYCKR_MENU_EDIT_COUNT] = {"Undo", "Redo", "Cut", "Copy", "Paste", "SelectAll"};
  if (command < KWYCKR_MENU_EDIT_COMMAND || command >= KWYCKR_MENU_EDIT_COMMAND + KWYCKR_MENU_EDIT_COUNT) return NULL;
  return commands[command - KWYCKR_MENU_EDIT_COMMAND];
}

static HMENU kwyckr_menu_edit_popup(void) {
  static const wchar_t *const labels[KWYCKR_MENU_EDIT_COUNT] = {
      L"&Undo\tCtrl+Z", L"&Redo\tCtrl+Y", L"Cu&t\tCtrl+X", L"&Copy\tCtrl+C", L"&Paste\tCtrl+V", L"Select &All\tCtrl+A"};
  HMENU popup = CreatePopupMenu();
  for (int index = 0; index < KWYCKR_MENU_EDIT_COUNT; index += 1) {
    if (index == 2 || index == 5) AppendMenuW(popup, MF_SEPARATOR, 0, NULL);
    AppendMenuW(popup, MF_STRING, (UINT_PTR)(KWYCKR_MENU_EDIT_COMMAND + index), labels[index]);
  }
  return popup;
}

static HMENU kwyckr_menu_window_popup(void) {
  HMENU popup = CreatePopupMenu();
  AppendMenuW(popup, MF_STRING, KWYCKR_MENU_MINIMIZE_COMMAND, L"Mi&nimize");
  AppendMenuW(popup, MF_STRING, KWYCKR_MENU_MAXIMIZE_COMMAND, L"Ma&ximize");
  return popup;
}

static BYTE kwyckr_menu_flags(int modifiers) {
  BYTE flags = FVIRTKEY;
  if (modifiers & KWYCKR_MENU_PRIMARY) flags |= FCONTROL;
  if (modifiers & KWYCKR_MENU_ALT) flags |= FALT;
  if (modifiers & KWYCKR_MENU_SHIFT) flags |= FSHIFT;
  return flags;
}

static void kwyckr_menus_install(HWND window) {
  HMENU bar = CreateMenu();
  HMENU file = kwyckr_menu_popup(KWYCKR_MENU_FILE);
  if (GetMenuItemCount(file) > 0) AppendMenuW(file, MF_SEPARATOR, 0, NULL);
  AppendMenuW(file, MF_STRING, KWYCKR_MENU_CLOSE_COMMAND, L"&Close Window\tCtrl+W");
  AppendMenuW(file, MF_STRING, KWYCKR_MENU_EXIT_COMMAND, L"E&xit\tCtrl+Q");
  AppendMenuW(bar, MF_POPUP, (UINT_PTR)file, L"&File");
  AppendMenuW(bar, MF_POPUP, (UINT_PTR)kwyckr_menu_edit_popup(), L"&Edit");
  kwyckr_menu_group(bar, KWYCKR_MENU_VIEW, L"&View");
  AppendMenuW(bar, MF_POPUP, (UINT_PTR)kwyckr_menu_window_popup(), L"&Window");
  kwyckr_menu_group(bar, KWYCKR_MENU_HELP, L"&Help");
  SetMenu(window, bar);
  ACCEL accelerators[KWYCKR_MENU_LIMIT + 2];
  int count = 0;
  accelerators[count++] = (ACCEL){FVIRTKEY | FCONTROL, 'W', KWYCKR_MENU_CLOSE_COMMAND};
  accelerators[count++] = (ACCEL){FVIRTKEY | FCONTROL, 'Q', KWYCKR_MENU_EXIT_COMMAND};
  for (int index = 0; index < KWYCKR_MENU_ITEM_COUNT && index < KWYCKR_MENU_LIMIT; index += 1) {
    const KwyckrMenuItem *item = &KWYCKR_MENU_ITEMS[index];
    if (item->key == 0) continue;
    accelerators[count++] = (ACCEL){kwyckr_menu_flags(item->modifiers), kwyckr_menu_key(item), (WORD)(KWYCKR_MENU_FIRST_COMMAND + index)};
  }
  g_menu_accelerators = CreateAcceleratorTableW(accelerators, count);
}

static void kwyckr_menus_refresh(HMENU popup) {
  for (int index = 0; index < KWYCKR_MENU_ITEM_COUNT && index < KWYCKR_MENU_LIMIT; index += 1) {
    UINT state = kwyckr_menu_enabled(&KWYCKR_MENU_ITEMS[index]) ? MF_ENABLED : MF_GRAYED;
    EnableMenuItem(popup, (UINT)(KWYCKR_MENU_FIRST_COMMAND + index), MF_BYCOMMAND | state);
  }
}

static BOOL kwyckr_menus_command(HWND window, UINT command) {
  if (kwyckr_tray_command(window, command)) return TRUE;
  if (command == KWYCKR_MENU_CLOSE_COMMAND || command == KWYCKR_MENU_EXIT_COMMAND) {
    PostMessageW(window, WM_CLOSE, 0, 0);
    return TRUE;
  }
  if (command == KWYCKR_MENU_MINIMIZE_COMMAND) {
    ShowWindow(window, SW_MINIMIZE);
    return TRUE;
  }
  if (command == KWYCKR_MENU_MAXIMIZE_COMMAND) {
    ShowWindow(window, IsZoomed(window) ? SW_RESTORE : SW_MAXIMIZE);
    return TRUE;
  }
  const char *edit = kwyckr_menu_edit_command(command);
  if (edit != NULL) {
    if (!kwyckr_menu_edit(edit)) MessageBeep(MB_OK);
    return TRUE;
  }
  int index = (int)command - KWYCKR_MENU_FIRST_COMMAND;
  if (index < 0 || index >= KWYCKR_MENU_ITEM_COUNT) return FALSE;
  const KwyckrMenuItem *item = &KWYCKR_MENU_ITEMS[index];
  if (!kwyckr_menu_enabled(item)) MessageBeep(MB_OK);
  else if (item->route != NULL) kwyckr_menu_open_route(item->route);
  else if (!g_menu_perform(item->id)) MessageBeep(MB_OK);
  return TRUE;
}

static BOOL kwyckr_menus_translate(HWND window, MSG *message) {
  return g_menu_accelerators != NULL && TranslateAcceleratorW(window, g_menu_accelerators, message) != 0;
}

static BOOL kwyckr_menus_key(HWND window, UINT key) {
  if (g_menu_accelerators == NULL) return FALSE;
  int modifiers = (GetKeyState(VK_CONTROL) < 0 ? KWYCKR_MENU_PRIMARY : 0) |
                  (GetKeyState(VK_MENU) < 0 ? KWYCKR_MENU_ALT : 0) |
                  (GetKeyState(VK_SHIFT) < 0 ? KWYCKR_MENU_SHIFT : 0);
  UINT command = 0;
  if (modifiers == KWYCKR_MENU_PRIMARY && key == 'W') command = KWYCKR_MENU_CLOSE_COMMAND;
  if (modifiers == KWYCKR_MENU_PRIMARY && key == 'Q') command = KWYCKR_MENU_EXIT_COMMAND;
  for (int index = 0; index < KWYCKR_MENU_ITEM_COUNT && index < KWYCKR_MENU_LIMIT; index += 1) {
    const KwyckrMenuItem *item = &KWYCKR_MENU_ITEMS[index];
    if (item->key != 0 && item->modifiers == modifiers && kwyckr_menu_key(item) == key) command = (UINT)(KWYCKR_MENU_FIRST_COMMAND + index);
  }
  if (command == 0) return FALSE;
  PostMessageW(window, WM_COMMAND, MAKEWPARAM(command, 1), 0);
  return TRUE;
}

static void kwyckr_menus_destroy(void) {
  if (g_menu_accelerators != NULL) DestroyAcceleratorTable(g_menu_accelerators);
  g_menu_accelerators = NULL;
}
