use super::bound_attribute_tests::BoundAttributeDriver;
use yckr_core::node_driver::NodeDriver;

struct BoundSelectedDriver;

impl BoundSelectedDriver {
    const RUNTIME: &'static str = include_str!("tac-client.js");
    const HARNESS: &'static str = r"
const Elements = {
  setAttribute: (element, name, value) => { element.attributes[name] = value },
  removeAttribute: (element, name) => { delete element.attributes[name] },
}
const BoundProperty = { takes: () => false }
const evaluate = async (value) => value
class LibraryTable {
  localName = 'w-data-table'
  attributes = {}
  set selected(value) { this.attributes.selected = String(value) }
}
const plain = (localName) => ({ localName, attributes: {} })
const bind = async (element, value) => {
  await applyAttributes(element, [{ name: 'selected', expression: value }], {}, 'body')
  return element
}
const table = await bind(new LibraryTable(), 'row-7')
const option = await bind(plain('option'), 'yes')
const chip = await bind(plain('w-chip'), true)
console.log(JSON.stringify([table.attributes.selected, option.selected, chip.selected]))
";

    fn run() -> serde_json::Value {
        let first = Self::RUNTIME
            .find("const applyAttributes = ")
            .expect("attribute part");
        let last = Self::RUNTIME
            .find("class StaticCache {")
            .expect("cache part");
        let source = format!(
            "{}{}{}{}",
            BoundAttributeDriver::rule(),
            Self::boolean_property(),
            &Self::RUNTIME[first..last],
            Self::HARNESS
        );
        let mut command = NodeDriver::command();
        command.args(["--input-type=module", "--eval", &source]);
        let output = NodeDriver::output(&mut command).expect("node harness");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success(),
            "{stdout}{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_str(stdout.trim()).expect("results")
    }

    fn boolean_property() -> &'static str {
        let first = Self::RUNTIME.find("class BooleanProperty {");
        let last = Self::RUNTIME.find("class BoundProperty {");
        first
            .zip(last)
            .map_or("", |(first, last)| &Self::RUNTIME[first..last])
    }
}

#[test]
fn a_bound_selected_text_stays_the_text_on_a_library_element() {
    if !NodeDriver::available() {
        eprintln!("skipping: node is unavailable");
        return;
    }
    assert_eq!(
        BoundSelectedDriver::run(),
        serde_json::json!(["row-7", true, true])
    );
}
