#![allow(clippy::expect_used)]

use super::unit_tool::UnitTool;
use crate::one_test_per_case::one_test_per_case;
use std::path::Path;

struct DescribedService {
    extension: &'static str,
    tool: UnitTool,
    unit: &'static str,
    files: [(&'static str, &'static str); 3],
}

impl DescribedService {
    const SERVICES: [Self; 11] = [
        Self {
            extension: "js",
            tool: UnitTool::Program {
                name: "node",
                flag: "--version",
            },
            unit: "client/tests/PriceServiceTest.js",
            files: [
                (
                    "client/services/PriceService.js",
                    r#"@Description("Prices one item and keeps the price")
@Service
@CacheSettings({"name":"prices","ttlMs":30000,"maxBytes":65536,"maxEntries":64})
export default class PriceService {
  behaviors;
  reads = 0;

  @Cached
  async price(@CacheKey sku, note) {
    this.reads += 1;
    return { sku, note, reads: this.reads };
  }
}
"#,
                ),
                (
                    "client/tests/PriceServiceTest.js",
                    r"@Test(PriceTestSetup)
export default class PriceServiceTest {
  async testCacheKeyLeavesTheOtherParameterOut() {
    const prices = this.construct(PriceService);
    prices.behaviors = this.behaviors;
    const first = await prices.price('anvil', 'first');
    const sameKey = await prices.price('anvil', 'second');
    const otherKey = await prices.price('lamp', 'third');
    Assert.equals({ sku: 'anvil', note: 'first', reads: 1 }, first);
    Assert.equals(first, sameKey, 'a parameter without CacheKey is not part of the key');
    Assert.equals({ sku: 'lamp', note: 'third', reads: 2 }, otherKey, 'a different CacheKey value reads again');
  }
}
",
                ),
                (
                    "client/tests/PriceTestSetup.js",
                    r"@TestSetup
class PriceTestSetup {
  static configure() {
    const entries = new Map();
    return {
      authorize: () => true,
      caches: {
        prices: {
          get: (key) => entries.get(key) ?? { hit: false },
          set: (key, value, policy) => { entries.set(key, { hit: true, value, expiresAt: policy.expiresAt }); },
          delete: (key) => { entries.delete(key); },
        },
      },
    };
  }
}
",
                ),
            ],
        },
        Self {
            extension: "ts",
            tool: UnitTool::Program {
                name: "bun",
                flag: "--version",
            },
            unit: "client/tests/PriceServiceTest.ts",
            files: [
                (
                    "client/services/PriceService.ts",
                    r#"@Description("Prices one item and keeps the price")
@Service
@CacheSettings({"name":"prices","ttlMs":30000,"maxBytes":65536,"maxEntries":64})
export default class PriceService {
  behaviors: unknown;
  reads = 0;

  @Cached
  async price(@CacheKey sku: string, note: string) {
    this.reads += 1;
    return { sku, note, reads: this.reads };
  }
}
"#,
                ),
                (
                    "client/tests/PriceServiceTest.ts",
                    r"@Test(PriceTestSetup)
export default class PriceServiceTest {
  async testCacheKeyLeavesTheOtherParameterOut() {
    const prices = this.construct(PriceService);
    prices.behaviors = this.behaviors;
    const first = await prices.price('anvil', 'first');
    const sameKey = await prices.price('anvil', 'second');
    const otherKey = await prices.price('lamp', 'third');
    Assert.equals({ sku: 'anvil', note: 'first', reads: 1 }, first);
    Assert.equals(first, sameKey, 'a parameter without CacheKey is not part of the key');
    Assert.equals({ sku: 'lamp', note: 'third', reads: 2 }, otherKey, 'a different CacheKey value reads again');
  }
}
",
                ),
                (
                    "client/tests/PriceTestSetup.ts",
                    r"@TestSetup
class PriceTestSetup {
  static configure() {
    const entries = new Map<string, unknown>();
    return {
      authorize: () => true,
      caches: {
        prices: {
          get: (key: string) => entries.get(key) ?? { hit: false },
          set: (key: string, value: unknown, policy: { expiresAt: number }) => { entries.set(key, { hit: true, value, expiresAt: policy.expiresAt }); },
          delete: (key: string) => { entries.delete(key); },
        },
      },
    };
  }
}
",
                ),
            ],
        },
        Self {
            extension: "dart",
            tool: UnitTool::Program {
                name: "dart",
                flag: "--version",
            },
            unit: "client/tests/PriceServiceTest.dart",
            files: [
                (
                    "client/services/PriceService.dart",
                    r#"@Description("Prices one item and keeps the price")
@Service
@CacheSettings({"name":"prices","ttlMs":30000,"maxBytes":65536,"maxEntries":64})
class PriceService {
  @Needs
  final BehaviorContext behaviors;
  int reads = 0;

  @Cached
  Future<Object?> price(@CacheKey String sku, String note) async {
    reads += 1;
    return {'sku': sku, 'note': note, 'reads': reads};
  }
}
"#,
                ),
                (
                    "client/tests/PriceServiceTest.dart",
                    r"@Test(PriceTestSetup)
class PriceServiceTest {
  Future<void> testCacheKeyLeavesTheOtherParameterOut() async {
    final prices = PriceService(behaviors!);
    final first = await prices.price('anvil', 'first');
    final sameKey = await prices.price('anvil', 'second');
    final otherKey = await prices.price('lamp', 'third');
    Assert.equals({'sku': 'anvil', 'note': 'first', 'reads': 1}, first);
    Assert.equals(first, sameKey, 'a parameter without CacheKey is not part of the key');
    Assert.equals({'sku': 'lamp', 'note': 'third', 'reads': 2}, otherKey, 'a different CacheKey value reads again');
  }
}
",
                ),
                (
                    "client/tests/PriceTestSetup.dart",
                    r"@TestSetup
class PriceTestSetup {
  static BehaviorAdapters configure(BehaviorExecution execution) {
    final entries = <String, Map<String, Object?>>{};
    return BehaviorAdapters(
      caches: {
        'prices': BehaviorCacheAdapter(
          get: (key, execution) async => entries[key] ?? <String, Object?>{'hit': false},
          set: (key, value, policy, expiresAt, execution) async {
            entries[key] = {'hit': true, 'value': value, 'expiresAt': expiresAt};
          },
          delete: (key, execution) async {
            entries.remove(key);
          },
        ),
      },
      authorize: (call, execution) async => true,
    );
  }
}
",
                ),
            ],
        },
        Self {
            extension: "rs",
            tool: UnitTool::Program {
                name: "rustc",
                flag: "--version",
            },
            unit: "client/tests/PriceServiceTest.rs",
            files: [
                (
                    "client/services/PriceService.rs",
                    r#"#[Description("Prices one item and keeps the price")]
#[Service]
#[CacheSettings({"name":"prices","ttlMs":30000,"maxBytes":65536,"maxEntries":64})]
pub struct PriceService {
    #[Needs]
    behaviors: BehaviorContext,
    reads: std::cell::Cell<f64>,
}
impl PriceService {
    #[Cached]
    pub fn price(&self, #[CacheKey] sku: BehaviorValue, note: BehaviorValue) -> BehaviorResult<BehaviorValue> {
        let reads = self.reads.get() + 1.0;
        self.reads.set(reads);
        Ok(BehaviorValue::object([("sku", sku), ("note", note), ("reads", BehaviorValue::Number(reads))]))
    }
}
"#,
                ),
                (
                    "client/tests/PriceServiceTest.rs",
                    r#"#[Test(PriceTestSetup)]
struct PriceServiceTest {
    #[Fake]
    behaviors: std::cell::RefCell<Option<BehaviorContext>>,
}
impl PriceServiceTest {
    fn new() -> Self {
        Self { behaviors: std::cell::RefCell::new(None) }
    }

    fn testCacheKeyLeavesTheOtherParameterOut(&self) {
        let prices: PriceService = self.construct();
        let first = prices.price(BehaviorValue::from("anvil"), BehaviorValue::from("first")).expect("first price");
        let same_key = prices.price(BehaviorValue::from("anvil"), BehaviorValue::from("second")).expect("same key");
        let other_key = prices.price(BehaviorValue::from("lamp"), BehaviorValue::from("third")).expect("other key");
        Assert::equals(BehaviorValue::object([("sku", BehaviorValue::from("anvil")), ("note", BehaviorValue::from("first")), ("reads", BehaviorValue::Number(1.0))]), first.clone());
        Assert::equals(first, same_key);
        Assert::equals(BehaviorValue::object([("sku", BehaviorValue::from("lamp")), ("note", BehaviorValue::from("third")), ("reads", BehaviorValue::Number(2.0))]), other_key);
    }
}
"#,
                ),
                (
                    "client/tests/PriceTestSetup.rs",
                    r#"#[TestSetup]
struct PriceTestSetup {}
impl PriceTestSetup {
    fn configure(_execution: &BehaviorExecution) -> BehaviorResult<BehaviorConfiguration> {
        #[derive(Default)]
        struct MemoryCache {
            entries: std::sync::Mutex<std::collections::BTreeMap<String, BehaviorCacheEntry>>,
        }
        impl BehaviorCacheAdapter for MemoryCache {
            fn get(&self, key: &str, _execution: &BehaviorExecution) -> BehaviorResult<Option<BehaviorCacheEntry>> {
                Ok(self.entries.lock().expect("read the cache").get(key).cloned())
            }

            fn set(&self, key: &str, value: BehaviorValue, write: &BehaviorCacheWrite) -> BehaviorResult<()> {
                let entry = BehaviorCacheEntry { value, expires_at: write.expires_at };
                self.entries.lock().expect("write the cache").insert(key.to_owned(), entry);
                Ok(())
            }

            fn delete(&self, key: &str, _execution: &BehaviorExecution) -> BehaviorResult<()> {
                self.entries.lock().expect("clear the cache").remove(key);
                Ok(())
            }
        }

        let mut configuration = BehaviorConfiguration::default();
        configuration.caches.insert("prices".into(), std::sync::Arc::new(MemoryCache::default()));
        configuration.authorize = Some(std::sync::Arc::new(|_call, _execution| Ok(true)));
        Ok(configuration)
    }
}
"#,
                ),
            ],
        },
        Self {
            extension: "cs",
            tool: UnitTool::Program {
                name: "dotnet",
                flag: "--version",
            },
            unit: "client/tests/PriceServiceTest.cs",
            files: [
                (
                    "client/services/PriceService.cs",
                    r#"[Description("Prices one item and keeps the price")]
[Service]
[CacheSettings({"name":"prices","ttlMs":30000,"maxBytes":65536,"maxEntries":64})]
public sealed class PriceService {
    public BehaviorContext behaviors;
    public int reads = 0;

    [Cached]
    public async System.Threading.Tasks.Task<BehaviorJSON> price([CacheKey] BehaviorJSON sku, BehaviorJSON note) {
        await System.Threading.Tasks.Task.CompletedTask;
        reads++;
        return BehaviorJSON.Object(new System.Collections.Generic.Dictionary<string, BehaviorJSON> {
            ["sku"] = sku,
            ["note"] = note,
            ["reads"] = BehaviorJSON.From(reads),
        });
    }
}
"#,
                ),
                (
                    "client/tests/PriceServiceTest.cs",
                    r#"[Test(typeof(PriceTestSetup))]
public sealed class PriceServiceTest {
    public void testCacheKeyLeavesTheOtherParameterOut() {
        var prices = new PriceService();
        prices.behaviors = this.behaviors;
        var first = prices.price(BehaviorJSON.From("anvil"), BehaviorJSON.From("first")).Result;
        var sameKey = prices.price(BehaviorJSON.From("anvil"), BehaviorJSON.From("second")).Result;
        var otherKey = prices.price(BehaviorJSON.From("lamp"), BehaviorJSON.From("third")).Result;
        Assert.equals("{\"note\":\"first\",\"reads\":1,\"sku\":\"anvil\"}", first.ToString());
        Assert.equals(first.ToString(), sameKey.ToString(), "a parameter without CacheKey is not part of the key");
        Assert.equals("{\"note\":\"third\",\"reads\":2,\"sku\":\"lamp\"}", otherKey.ToString(), "a different CacheKey value reads again");
    }
}
"#,
                ),
                (
                    "client/tests/PriceTestSetup.cs",
                    r#"[TestSetup]
public sealed class PriceTestSetup {
    public static BehaviorAdapters configure(BehaviorExecution execution) {
        var adapters = new BehaviorAdapters();
        adapters.caches["prices"] = new MemoryPrices();
        adapters.authorize = (call, current) => System.Threading.Tasks.Task.FromResult(true);
        return adapters;
    }

    public sealed class MemoryPrices : BehaviorCacheAdapter {
        private readonly System.Collections.Generic.Dictionary<string, BehaviorJSON> entries = new System.Collections.Generic.Dictionary<string, BehaviorJSON>();

        public System.Threading.Tasks.Task<BehaviorJSON> get(string key, BehaviorExecution execution) {
            if (entries.TryGetValue(key, out var entry)) return System.Threading.Tasks.Task.FromResult(entry);
            return System.Threading.Tasks.Task.FromResult(BehaviorJSON.Parse("{\"hit\":false}"));
        }

        public System.Threading.Tasks.Task set(string key, BehaviorJSON value, BehaviorJSON policy, long expiresAt, BehaviorExecution execution) {
            entries[key] = BehaviorJSON.Object(new System.Collections.Generic.Dictionary<string, BehaviorJSON> {
                ["hit"] = BehaviorJSON.From(true),
                ["value"] = value,
                ["expiresAt"] = BehaviorJSON.From(expiresAt),
            });
            return System.Threading.Tasks.Task.CompletedTask;
        }

        public System.Threading.Tasks.Task delete(string key, BehaviorExecution execution) {
            entries.Remove(key);
            return System.Threading.Tasks.Task.CompletedTask;
        }
    }
}
"#,
                ),
            ],
        },
        Self {
            extension: "kt",
            tool: UnitTool::Program {
                name: "kotlinc",
                flag: "-version",
            },
            unit: "client/tests/PriceServiceTest.kt",
            files: [
                (
                    "client/services/PriceService.kt",
                    r#"@Description("Prices one item and keeps the price")
@Service
@CacheSettings({"name":"prices","ttlMs":30000,"maxBytes":65536,"maxEntries":64})
class PriceService() {
    private lateinit var behaviors: Behaviors.Context
    var reads: Int = 0

    constructor(context: Behaviors.Context) : this() {
        behaviors = context
    }

    @Cached
    fun price(@CacheKey sku: String, note: String): Any? {
        reads++
        return mapOf("sku" to sku, "note" to note, "reads" to reads)
    }
}
"#,
                ),
                (
                    "client/tests/PriceServiceTest.kt",
                    r#"@Test(PriceTestSetup::class)
class PriceServiceTest {
    fun testCacheKeyLeavesTheOtherParameterOut() {
        val prices = PriceService(behaviors!!)
        val first = prices.price("anvil", "first")
        val sameKey = prices.price("anvil", "second")
        val otherKey = prices.price("lamp", "third")
        Assert.equals(mapOf("sku" to "anvil", "note" to "first", "reads" to 1), first)
        Assert.equals(first, sameKey, "a parameter without CacheKey is not part of the key")
        Assert.equals(mapOf("sku" to "lamp", "note" to "third", "reads" to 2), otherKey, "a different CacheKey value reads again")
    }
}
"#,
                ),
                (
                    "client/tests/PriceTestSetup.kt",
                    r#"@TestSetup
class PriceTestSetup {
    companion object {
        fun configure(execution: Behaviors.Execution): Behaviors.Configuration {
            val entries = mutableMapOf<String, Behaviors.Entry>()
            return Behaviors.Configuration(
                caches = mapOf("prices" to object : Behaviors.CacheAdapter {
                    override fun get(key: String, execution: Behaviors.Execution): Behaviors.Entry = entries[key] ?: Behaviors.Entry()
                    override fun set(key: String, value: Any?, execution: Behaviors.Write) {
                        entries[key] = Behaviors.Entry(true, value, execution.expiresAt)
                    }
                    override fun delete(key: String, execution: Behaviors.Execution) {
                        entries.remove(key)
                    }
                }),
                authorize = Behaviors.Authorization { _, _ -> true }
            )
        }
    }
}
"#,
                ),
            ],
        },
        Self {
            extension: "swift",
            tool: UnitTool::Program {
                name: "swiftc",
                flag: "--version",
            },
            unit: "client/tests/PriceServiceTest.swift",
            files: [
                (
                    "client/services/PriceService.swift",
                    r#"@Description("Prices one item and keeps the price")
@Service
@CacheSettings({"name":"prices","ttlMs":30000,"maxBytes":65536,"maxEntries":64})
final class PriceService {
    @Needs
    let behaviors: BehaviorContext
    var reads: Int = 0

    @Cached
    func price(@CacheKey _ sku: String, _ note: String) async throws -> BehaviorJSON {
        reads += 1
        return .object(["sku": .string(sku), "note": .string(note), "reads": .number(Double(reads))])
    }
}
"#,
                ),
                (
                    "client/tests/PriceServiceTest.swift",
                    r#"@Test(PriceTestSetup)
final class PriceServiceTest {
    func testCacheKeyLeavesTheOtherParameterOut() async throws {
        let prices = PriceService(behaviors: behaviors!)
        let first = try await prices.price("anvil", "first")
        let sameKey = try await prices.price("anvil", "second")
        let otherKey = try await prices.price("lamp", "third")
        try Assert.equals(BehaviorJSON.object(["sku": .string("anvil"), "note": .string("first"), "reads": .number(1)]), first)
        try Assert.equals(first, sameKey, "a parameter without CacheKey is not part of the key")
        try Assert.equals(BehaviorJSON.object(["sku": .string("lamp"), "note": .string("third"), "reads": .number(2)]), otherKey, "a different CacheKey value reads again")
    }
}
"#,
                ),
                (
                    "client/tests/PriceTestSetup.swift",
                    r#"@TestSetup
final class PriceTestSetup {
    final class Entries {
        var values: [String: BehaviorJSON] = [:]
    }

    static func configure(_ execution: BehaviorExecution) -> BehaviorAdapters {
        let entries = Entries()
        var adapters = BehaviorAdapters()
        adapters.caches["prices"] = BehaviorCacheAdapter(
            get: { key, _ in
                entries.values[key] ?? .object(["hit": .bool(false)])
            },
            set: { key, value, _, expiresAt, _ in
                entries.values[key] = .object(["hit": .bool(true), "value": value, "expiresAt": .number(Double(expiresAt))])
            },
            delete: { key, _ in
                entries.values.removeValue(forKey: key)
            })
        adapters.authorize = { _, _ in true }
        return adapters
    }
}
"#,
                ),
            ],
        },
        Self {
            extension: "go",
            tool: UnitTool::Program {
                name: "go",
                flag: "version",
            },
            unit: "client/tests/PriceServiceTest.go",
            files: [
                (
                    "client/services/PriceService.go",
                    r#"// @Description("Prices one item and keeps the price")
// @Service
// @CacheSettings({"name":"prices","ttlMs":30000,"maxBytes":65536,"maxEntries":64})
type PriceService struct {
	behaviors *BehaviorContext
	Reads     int
}

// @Cached
func (prices *PriceService) Price(
	// @CacheKey
	sku BehaviorValue,
	note BehaviorValue,
) (BehaviorValue, error) {
	prices.Reads++
	return map[string]any{"sku": sku, "note": note, "reads": prices.Reads}, nil
}
"#,
                ),
                (
                    "client/tests/PriceServiceTest.go",
                    r#"// @Test(PriceTestSetup)
type PriceServiceTest struct {
	// @Fake
	behaviors *BehaviorContext
}

func (test *PriceServiceTest) TestCacheKeyLeavesTheOtherParameterOut() {
	prices := &PriceService{}
	test.construct(prices)
	first, err := prices.Price("anvil", "first")
	Assert.Equals(nil, err)
	sameKey, err := prices.Price("anvil", "second")
	Assert.Equals(nil, err)
	otherKey, err := prices.Price("lamp", "third")
	Assert.Equals(nil, err)
	Assert.Equals(map[string]any{"sku": "anvil", "note": "first", "reads": 1.0}, first)
	Assert.Equals(first, sameKey, "a parameter without CacheKey is not part of the key")
	Assert.Equals(map[string]any{"sku": "lamp", "note": "third", "reads": 2.0}, otherKey, "a different CacheKey value reads again")
}
"#,
                ),
                (
                    "client/tests/PriceTestSetup.go",
                    r#"import "sync"

// @TestSetup
type PriceTestSetup struct {
	lock    sync.Mutex
	entries map[string]BehaviorCacheEntry
}

func (*PriceTestSetup) Configure(execution *BehaviorExecution) (*BehaviorConfiguration, error) {
	config := NewBehaviorConfiguration()
	config.Caches["prices"] = &PriceTestSetup{entries: map[string]BehaviorCacheEntry{}}
	config.Authorize = func(call *BehaviorAuthorizationCall, execution *BehaviorExecution) (bool, error) {
		return true, nil
	}
	return config, nil
}

func (memory *PriceTestSetup) Get(key string, execution *BehaviorExecution) (*BehaviorCacheEntry, error) {
	memory.lock.Lock()
	defer memory.lock.Unlock()
	entry, present := memory.entries[key]
	if !present {
		return nil, nil
	}
	return &entry, nil
}

func (memory *PriceTestSetup) Set(key string, value BehaviorValue, write *BehaviorCacheWrite) error {
	memory.lock.Lock()
	defer memory.lock.Unlock()
	memory.entries[key] = BehaviorCacheEntry{Value: value, ExpiresAt: write.ExpiresAt}
	return nil
}

func (memory *PriceTestSetup) Delete(key string, execution *BehaviorExecution) error {
	memory.lock.Lock()
	defer memory.lock.Unlock()
	delete(memory.entries, key)
	return nil
}
"#,
                ),
            ],
        },
        Self {
            extension: "rb",
            tool: UnitTool::Program {
                name: "ruby",
                flag: "--version",
            },
            unit: "client/tests/PriceServiceTest.rb",
            files: [
                (
                    "client/services/PriceService.rb",
                    r#"#[Description("Prices one item and keeps the price")]
#[Service]
#[CacheSettings({"name":"prices","ttlMs":30000,"maxBytes":65536,"maxEntries":64})]
class PriceService
  # @return [Integer]
  attr_reader :reads

  def initialize
    @reads = 0
  end

  # @param sku [String]
  # @param note [String]
  # @return [Hash]
  #[Cached]
  def price(
    #[CacheKey]
    sku,
    note
  )
    @reads += 1
    { "sku" => sku, "note" => note, "reads" => @reads }
  end
end
"#,
                ),
                (
                    "client/tests/PriceServiceTest.rb",
                    r#"#[Test(PriceTestSetup)]
class PriceServiceTest
  # @return [void]
  def test_cache_key_leaves_the_other_parameter_out
    prices = construct(PriceService)
    first = prices.price("anvil", "first")
    same_key = prices.price("anvil", "second")
    other_key = prices.price("lamp", "third")
    Assert.equals({ "sku" => "anvil", "note" => "first", "reads" => 1 }, first)
    Assert.equals(first, same_key, "a parameter without CacheKey is not part of the key")
    Assert.equals({ "sku" => "lamp", "note" => "third", "reads" => 2 }, other_key, "a different CacheKey value reads again")
  end
end
"#,
                ),
                (
                    "client/tests/PriceTestSetup.rb",
                    r#"#[TestSetup]
class PriceTestSetup
  # @param execution [BehaviorExecution]
  # @return [Hash]
  def self.configure(execution)
    entries = {}
    {
      caches: {
        prices: {
          get: ->(key, _execution) { entries.fetch(key, { "hit" => false }) },
          set: ->(key, value, execution) { entries[key] = { "hit" => true, "value" => value, "expiresAt" => execution.expires_at } },
          delete: ->(key, _execution) { entries.delete(key) }
        }
      },
      authorize: ->(_call, _execution) { true }
    }
  end
end
"#,
                ),
            ],
        },
        Self {
            extension: "py",
            tool: UnitTool::Program {
                name: "python3",
                flag: "--version",
            },
            unit: "client/tests/LabelServiceTest.py",
            files: [
                (
                    "client/services/LabelService.py",
                    r#"@description("Gives the label of one item")
@service
class LabelService:
    def label(self, sku: str) -> str:
        return 'item ' + sku
"#,
                ),
                (
                    "client/tests/LabelServiceTest.py",
                    r"@Test(LabelTestSetup)
class LabelServiceTest:
    def test_a_described_service_runs(self):
        Assert.equals('item anvil', LabelService().label('anvil'))
",
                ),
                (
                    "client/tests/LabelTestSetup.py",
                    r"@TestSetup
class LabelTestSetup:
    @staticmethod
    def configure(execution):
        return {}
",
                ),
            ],
        },
        Self {
            extension: "hpp",
            tool: UnitTool::CppTestCompiler,
            unit: "client/tests/LabelServiceTest.hpp",
            files: [
                (
                    "client/services/LabelService.hpp",
                    r#"#pragma once
#include <string>

class [[Service, Description("Gives the label of one item")]] LabelService {
public:
    std::string label(const std::string& sku) const { return "item " + sku; }
};
"#,
                ),
                (
                    "client/tests/LabelServiceTest.hpp",
                    r#"#pragma once
#include <string>

class [[Test(LabelTestSetup)]] LabelServiceTest {
public:
    void testADescribedServiceRuns() {
        LabelService labels = construct<LabelService>();
        Assert::equals(std::string("item anvil"), labels.label("anvil"));
    }
};
"#,
                ),
                (
                    "client/tests/LabelTestSetup.hpp",
                    r"#pragma once

class [[TestSetup]] LabelTestSetup {
public:
    static BehaviorAdapters configure(const BehaviorExecution&) {
        return BehaviorAdapters();
    }
};
",
                ),
            ],
        },
    ];

    fn named(extension: &str) -> &'static Self {
        Self::SERVICES
            .iter()
            .find(|service| service.extension == extension)
            .unwrap_or_else(|| panic!("no case named {extension:?}"))
    }

    fn extensions() -> Vec<&'static str> {
        Self::SERVICES
            .iter()
            .map(|service| service.extension)
            .collect()
    }

    fn write(&self, root: &Path) {
        for (relative, source) in self.files {
            let path = root.join(relative);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("directories");
            std::fs::write(path, source).expect("source");
        }
    }

    fn report(&self) -> super::TestReport {
        let root = tempfile::tempdir().expect("project");
        self.write(root.path());
        super::run(root.path(), Path::new(self.unit))
            .unwrap_or_else(|failure| panic!("{}: {failure:?}", self.extension))
    }
}

fn cache_keys_and_descriptions_run_in(extension: &str) {
    let service = DescribedService::named(extension);
    if !service.tool.available() {
        return;
    }
    let cases = service.report().cases;
    assert_eq!(cases.len(), 1, "{extension}: {cases:?}");
    assert!(cases[0].passed, "{extension}: {cases:?}");
}

one_test_per_case!(
    tac_cache_keys_and_descriptions_run_in_every_language,
    cache_keys_and_descriptions_run_in,
    all DescribedService::extensions(),
    [
        javascript => "js",
        typescript => "ts",
        dart => "dart",
        rust => "rs",
        csharp => "cs",
        kotlin => "kt",
        swift => "swift",
        go => "go",
        ruby => "rb",
        python => "py",
        cpp => "hpp",
    ]
);
