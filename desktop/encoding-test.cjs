const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

// Exercise the actual offline-page functions without launching its UI.
const html = fs.readFileSync(path.join(__dirname, "../web/转码器.html"), "utf8");
const script = html.match(/<script>([\s\S]*?)<\/script>/)[1].split("    const source =")[0];
const context = vm.createContext({ TextEncoder, TextDecoder });
vm.runInContext(script + "\nthis.codec = { convert, convertEncoding, decodeGbk, reversePartial };", context);
const { convert, convertEncoding, decodeGbk, reversePartial } = context.codec;
const missing = "［缺字］";
const escapePattern = text => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

function assertKnownText(original, restored) {
  const pattern = restored.split(missing).map(escapePattern).join("[\\s\\S]+");
  assert.match(original, new RegExp("^" + pattern + "$", "u"), JSON.stringify({ original, restored }));
}

for (const [plain, coded, restored = plain] of [
  ["我这里搞定了", "鎴戣繖閲屾悶瀹氫簡"],
  ["润康！！你还活着！！", "娑﹀悍锛侊紒浣犺繕娲荤潃锛侊紒"],
  ["你为啥不回我消息", "浣犱负鍟ヤ笉鍥炴垜娑堟伅"],
  ["不知道", "涓嶇煡閬�", "不知［缺字］"],
  ["她不是14号就不见了吗", "濂逛笉鏄�14鍙峰氨涓嶈�佷簡鍚�", "她不［缺字］14号就不［缺字］了［缺字］"],
  ["对不起对不起", "瀵逛笉璧峰�逛笉璧�", "对不起［缺字］不［缺字］"]
]) {
  assert.equal(convert(plain), coded);
  assert.equal(convert(coded), restored);
  assertKnownText(plain, restored);
}

for (const [input, expected] of [
  ["梁嘉豪：鎴戣繖閲屾悶瀹氫簡。", "梁嘉豪：我这里搞定了。"],
  ["备注 鎴戣繖閲屾悶瀹氫簡", "备注 我这里搞定了"],
  ["😀鎴戣繖閲屾悶瀹氫簡。", "😀我这里搞定了。"],
  ["梁嘉豪：娑﹀悍锛侊紒浣犺繕娲荤潃锛侊紒", "梁嘉豪：润康！！你还活着！！"],
  ["梁嘉豪：涓嶇煡閬�", "梁嘉豪：不知［缺字］"],
  ["鎴戣繖閲屾悶瀹氫簡 14:31:00", "我这里搞定了 14:31:00"],
  ["梁嘉豪 14:31:00\r\n鎴戣繖閲屾悶瀹氫簡", "梁嘉豪 14:31:00\n我这里搞定了"],
  ["你好\n\n梁嘉豪 14:31:00\nABC", "浣犲ソ\n\n梁嘉豪 14:31:00\nABC"],
  ["瀵� 濂瑰�跺氨鍦ㄦ煶婀炬潙涓夌粍", "［缺字］ 她［缺字］就在柳湾村三组"]
]) assert.equal(convert(input), expected);

for (const invalid of ["你好�", "�你好", "A�", "�A", "涓你好�"]) {
  assert.equal(reversePartial(invalid), null);
}

// Multiple originals really can produce the same damaged input. Do not guess.
const forward = text => decodeGbk(new TextEncoder().encode(text));
for (const original of ["对", "寡", "寿"]) assert.equal(forward(original), "瀵�");

// A known original can restore a lossy result, but a collision must not guess.
const memory = new Map();
const codedTitle = "宸�濡栫帇涔嬫��";
assert.equal(convert(codedTitle, null, memory), "［缺字］妖王之［缺字］");
assert.equal(convert("巫妖王之怒", null, memory), codedTitle);
assert.equal(convert(codedTitle, null, memory), "巫妖王之怒");
assert.equal(convert("巫妖王之怨", null, memory), codedTitle);
assert.equal(convert(codedTitle, null, memory), "［缺字］妖王之［缺字］");
assert.equal(convert("巫妖王之怒", null, memory), codedTitle);
assert.equal(convert(codedTitle, null, memory), "［缺字］妖王之［缺字］");
assert.equal(convert(codedTitle, null, new Map()), "［缺字］妖王之［缺字］");

let seed = 0x41931;
const random = maximum => {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return Math.floor(seed / 0x100000000 * maximum);
};
const alphabet = [
  ..."我这里搞定了不知道她不是号就见吗对起润康你还活着为啥回消息梁嘉豪标签中文汉字ABCxyz019 !?：，。（）[]\t",
  "😀", "🙂", "𠮷", "é", "©", "\ufeff"
];
for (let test = 0; test < 5000; test++) {
  let original = "";
  for (let count = 1 + random(24); count; count--) original += alphabet[random(alphabet.length)];
  assertKnownText(original, convertEncoding(forward(original)));
}
console.log("PASS: video reverse conversion, partial recovery, mixed labels, CRLF, timestamps, 5000 round-trips without invented text.");
