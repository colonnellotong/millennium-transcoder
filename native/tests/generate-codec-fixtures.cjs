// Regenerate the Rust compatibility fixtures from the standalone web converter.
// Run: node native/tests/generate-codec-fixtures.cjs
// Test-only data; no JavaScript or fixtures are bundled in the native core.
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const root = path.resolve(__dirname, "../..");
const html = fs.readFileSync(path.join(root, "web/转码器.html"), "utf8");
const script = html.match(/<script>([\s\S]*?)<\/script>/)[1].split("    const source =")[0];
const context = vm.createContext({ TextEncoder, TextDecoder });
vm.runInContext(script + "\nthis.codec = {convert, decodeGbk};", context);
const { convert, decodeGbk } = context.codec;
const forward = text => decodeGbk(new TextEncoder().encode(text));
const fixtures = { stateless: [], sessions: [] };
const add = input => fixtures.stateless.push([input, convert(input)]);
const session = inputs => {
  const memory = new Map();
  fixtures.sessions.push(inputs.map(input => [input, convert(input, null, memory)]));
};

const examples = [
  "我这里搞定了", "润康！！你还活着！！", "你为啥不回我消息", "不知道",
  "她不是14号就不见了吗", "对不起对不起", "巫妖王之怒", "巫妖王之怨", "巫妖王之思",
  "你好", "对", "寡", "寿", "", "A�", "�A", "你好�", "�你好", "涓你好�",
  "瀵� 濂瑰�跺氨鍦ㄦ煶婀炬潙涓夌粍", "你好\n\n梁嘉豪 14:31:00\nABC",
  "\r\n  \uFEFF我这里搞定了\r\n你好\rABC\n",
];
for (const original of examples) {
  add(original);
  add(forward(original));
  add("梁嘉豪：" + forward(original) + "。");
  add("😀" + forward(original) + " 14:31:00");
}
for (const whitespace of ["\t", "\n", "\v", "\f", "\r", " ", "\u0085", "\u00a0",
  "\u1680", "\u2000", "\u200a", "\u2028", "\u2029", "\u202f", "\u205f", "\u3000", "\ufeff"]) {
  add(whitespace + "你好" + whitespace + "\n梁嘉豪" + whitespace);
  add("梁嘉豪" + whitespace + "鎴戣繖閲屾悶瀹氫簡");
}
for (const digits of ["14:31:00", "１４:３１:００", "١٤:٣١:٠٠", "𝟙𝟜:𝟛𝟙:𝟘𝟘", "¹⁴:³¹:⁰⁰"]) {
  add("梁嘉豪 " + digits);
  add("鎴戣繖閲屾悶瀹氫簡 " + digits);
  add("梁嘉豪 " + digits + "\u2028\n你好");
}

let seed = 0x41931;
const random = maximum => {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return Math.floor(seed / 0x100000000 * maximum);
};
const alphabet = [..."我这里搞定了不知道她不是号就见吗对起润康你还活着为啥回消息梁嘉豪标签中文汉字ABCxyz019 !?：，。（）[]\t",
  "😀", "🙂", "𠮷", "é", "©", "\ufeff"];
const randomInputs = [];
for (let test = 0; test < 2500; test++) {
  let original = "";
  for (let count = 1 + random(24); count; count--) original += alphabet[random(alphabet.length)];
  add(original);
  add(forward(original));
  if (test < 100) randomInputs.push(original, forward(original));
}
for (let test = 0; test < 500; test++) {
  let original = "";
  for (let count = 1 + random(16); count; count--) {
    let scalar;
    do scalar = random(0x110000); while (scalar >= 0xd800 && scalar <= 0xdfff);
    original += String.fromCodePoint(scalar);
  }
  add(original);
  add(forward(original));
}
session(["宸�濡栫帇涔嬫��", "巫妖王之怒", "宸�濡栫帇涔嬫��", "巫妖王之怨",
  "宸�濡栫帇涔嬫��", "巫妖王之怒", "宸�濡栫帇涔嬫��", "对", "瀵�", "寡", "瀵�"]);
session(randomInputs);
session(["不知道", ...Array.from({ length: 260 }, (_, index) => "不知道" + index),
  forward("不知道"), forward("不知道0"), forward("不知道259")]);
const fixtureDir = path.join(__dirname, "fixtures");
fs.mkdirSync(fixtureDir, { recursive: true });
fs.writeFileSync(path.join(fixtureDir, "js-codec.json"), JSON.stringify(fixtures) + "\n");
console.log(`${fixtures.stateless.length} stateless cases and ${fixtures.sessions.reduce((n, s) => n + s.length, 0)} session steps generated from the existing JS implementation.`);
