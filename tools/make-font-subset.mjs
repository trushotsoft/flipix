// 收集界面用到的全部非 ASCII 字，写进 .cache/charset.txt，再交给
// tools/make-font-subset.py 用 fonttools 裁成 woff2。
//
// 为什么不在线裁：Google Fonts 的 text= 接口在 280 字左右会静默截断，
// 返回的 woff2 少十几个字，界面上这些字会退回系统字体——字号、字重、基线都对不上，
// 但一眼看不出来。本地裁没有上限，也不依赖网络。
//
// 用法（项目根目录）：node tools/make-font-subset.mjs [--dry]
//   依赖：pip install fonttools brotli
//   字体源：curl -L -o .cache/NotoSansSC-var.ttf \
//     "https://raw.githubusercontent.com/google/fonts/main/ofl/notosanssc/NotoSansSC%5Bwght%5D.ttf"
import { readFileSync, writeFileSync, mkdirSync, existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
import { execFileSync } from "node:child_process";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const read = (p) => readFileSync(join(root, p), "utf8");

const html = read("src/index.html").replace(/<!--[\s\S]*?-->/g, "");
const js = read("src/main.js")
  .replace(/\/\*[\s\S]*?\*\//g, "")
  .replace(/(^|[^:])\/\/[^\n]*/g, "$1");

// 只收「用户看得见」的字：JS 的字符串字面量、HTML 的文本节点与提示属性。
// 注释里的中文不渲染，收进来只是白白撑大 woff2。
const parts = [
  ...[...js.matchAll(/"([^"\n]*)"|'([^'\n]*)'|`([^`]*)`/g)].map((m) => m[1] ?? m[2] ?? m[3]),
  ...[...html.matchAll(/>([^<]+)</g)].map((m) => m[1]),
  ...[...html.matchAll(/(?:title|placeholder|aria-label|alt)="([^"]*)"/g)].map((m) => m[1]),
];

const set = new Set();
for (const ch of parts.join("")) if (ch.codePointAt(0) > 0x7e) set.add(ch);
const text = [...set].sort().join("");
const han = [...set].filter((c) => /[\u4e00-\u9fff]/.test(c)).length;
console.log(`字表：非 ASCII ${set.size} 个，其中汉字 ${han} 个`);

if (process.argv.includes("--dry")) process.exit(0);

if (!existsSync(join(root, ".cache"))) mkdirSync(join(root, ".cache"), { recursive: true });
writeFileSync(join(root, ".cache/charset.txt"), text, "utf8");

execFileSync(process.env.PYTHON || "python", [join(root, "tools/make-font-subset.py")], {
  cwd: root,
  stdio: "inherit",
});
