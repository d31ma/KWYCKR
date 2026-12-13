  private boolean menuReady(String event) {
    return dev.kwyckr.host.KwyckrRust.menuReady(event);
  }

  private void menuPerform(MenuRoute entry) {
    dev.kwyckr.host.KwyckrRust.menuAction(entry.id,
        performed -> runOnUiThread(() -> record(performed ? "menu.action" : "menu.refused")));
  }
