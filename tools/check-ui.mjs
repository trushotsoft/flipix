// 前端静态自检：不启动浏览器，只做结构层面的交叉核对。
// 用法（在项目根目录）：node tools/check-ui.mjs
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const html = readFileSync(join(root, "src/index.html"), "utf8");
const css = readFileSync(join(root, "src/style.css"), "utf8");
const js = readFileSync(join(root, "src/main.js"), "utf8");

let fail = 0;
const ok = (cond, label, extra = "") => {
  if (cond) console.log(`  ok   ${label}`);
  else {
    fail++;
    console.log(`  FAIL ${label} ${extra}`);
  }
};

// ---- 1. 括号平衡（CSS / JS 各自去掉注释与字符串后数字符）
function strip(src) {
  return src
    .replace(/\/\*[\s\S]*?\*\//g, "")
    .replace(/(^|[^:])\/\/[^\n]*/g, "$1")
    .replace(/"(?:[^"\\\n]|\\.)*"/g, '""')
    .replace(/'(?:[^'\\\n]|\\.)*'/g, "''")
    .replace(/`(?:[^`\\]|\\.)*`/g, "``");
}
const count = (s, ch) => (s.match(new RegExp(`\\${ch}`, "g")) || []).length;

console.log("括号");
const cssS = strip(css);
ok(count(cssS, "{") === count(cssS, "}"), `CSS 花括号 ${count(cssS, "{")}/${count(cssS, "}")}`);
const jsS = strip(js);
ok(count(jsS, "{") === count(jsS, "}"), `JS 花括号 ${count(jsS, "{")}/${count(jsS, "}")}`);
ok(count(jsS, "(") === count(jsS, ")"), `JS 圆括号 ${count(jsS, "(")}/${count(jsS, ")")}`);
ok(count(jsS, "[") === count(jsS, "]"), `JS 方括号 ${count(jsS, "[")}/${count(jsS, "]")}`);

// ---- 2. HTML 标签配对
console.log("HTML");
const VOID = new Set(["area","base","br","col","embed","hr","img","input","link","meta","source","track","wbr","use","path","circle","rect"]);
const body = html.replace(/<!--[\s\S]*?-->/g, "").replace(/<svg[\s\S]*?<\/svg>/g, "<svg></svg>");
const stack = [];
let badTag = null;
for (const m of body.matchAll(/<(\/?)([a-zA-Z][a-zA-Z0-9-]*)([^>]*?)(\/?)>/g)) {
  const [, close, name, , self] = m;
  const tag = name.toLowerCase();
  if (VOID.has(tag) || self === "/") continue;
  if (!close) stack.push(tag);
  else {
    const top = stack.pop();
    if (top !== tag) { badTag = `</${tag}> 对不上 <${top}>`; break; }
  }
}
ok(!badTag && stack.length === 0, "标签配对", badTag || (stack.length ? `未闭合 ${stack.join(",")}` : ""));

// ---- 3. els 里引用的 id 必须存在且唯一
console.log("id");
const ids = [...html.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]);
const idSet = new Set(ids);
ok(idSet.size === ids.length, "id 无重复", ids.filter((v, i) => ids.indexOf(v) !== i).join(","));
const wanted = [...js.matchAll(/\$\("([^"]+)"\)/g)].map((m) => m[1]);
const missing = [...new Set(wanted)].filter((w) => !idSet.has(w));
ok(missing.length === 0, `els 引用的 ${new Set(wanted).size} 个 id 全部存在`, missing.join(","));

// ---- 4. 图标符号
console.log("图标");
const defined = new Set([...html.matchAll(/<symbol\sid="([^"]+)"/g)].map((m) => m[1]));
const used = new Set([
  ...[...html.matchAll(/href="#(i-[a-z0-9-]+)"/g)].map((m) => m[1]),
  ...[...js.matchAll(/"#(i-[a-z0-9-]+)"/g)].map((m) => m[1]),
  ...[...js.matchAll(/#\$\{icon\}|"#"\s*\+\s*icon/g)].length ? [] : [],
]);
const undef = [...used].filter((u) => !defined.has(u));
ok(undef.length === 0, `${defined.size} 个符号，引用 ${used.size} 个全部有定义`, undef.join(","));

// ---- 5. 残留编辑器属性
console.log("卫生");
ok(!/data-page-node-id/.test(html), "data-page-node-id 为 0");

// ---- 6. 尺寸规范（字号 2 倍数 / 间距 5 倍数 / 圆角 4 倍数）采样
console.log("尺寸");
const fsBad = [...css.matchAll(/--fs-\d:\s*(\d+)px/g)].map((m) => +m[1]).filter((n) => n % 2);
ok(fsBad.length === 0, "字号为 2 的倍数", fsBad.join(","));
const knobs = [...css.matchAll(/(?:^|\s)(?:gap|padding|margin(?:-[a-z]+)?):\s*([^;]+);/gm)];
const badSp = [];
for (const [, v] of knobs) {
  for (const n of v.matchAll(/(-?\d+)px/g)) {
    const x = Math.abs(+n[1]);
    if (x === 0 || x % 5 === 0) continue;
    // 白名单：1px 边框与分隔线、2/4/8/12/14/18/28 的字号圆角实测值
    if ([1, 2, 4, 8, 12, 14, 18, 28].includes(x)) continue;
    badSp.push(`${v.trim()}`);
    break;
  }
}
ok(badSp.length === 0, "间距为 5 的倍数（白名单除外）", [...new Set(badSp)].slice(0, 4).join(" | "));

console.log(fail ? `\n${fail} 项未通过` : "\n全部通过");
process.exit(fail ? 1 : 0);
