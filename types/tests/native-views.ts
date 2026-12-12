class BasketService {
  total = 0;

  add(): void {
    this.total += 1;
  }

  summary(view: NativeViewBuilder): NativeView {
    return view.verticalStack('root', [
      view.text('total', `Total: ${this.total}`),
      view.button('add', 'Add one').onTap('add'),
    ]);
  }

  plainButton(view: NativeViewBuilder): NativeView {
    return view.button('add', 'Add one');
  }
}
void BasketService;

class InvalidNativeViews {
  oneChild(view: NativeViewBuilder): NativeView {
    // @ts-expect-error A stack takes a list of nodes.
    return view.verticalStack('root', view.text('total', 'Total'));
  }

  tapOnText(view: NativeViewBuilder): NativeView {
    // @ts-expect-error Only a button has onTap.
    return view.text('total', 'Total').onTap('add');
  }

  unknownKind(node: NativeView): NativeView {
    // @ts-expect-error The first slice knows only verticalStack, text and button.
    const kind: NativeView['kind'] = 'toggle';
    void kind;
    return node;
  }
}
void InvalidNativeViews;
