# 从 Noto Sans SC 可变字体本地裁子集，输出 src/assets/hansans-{400,700}.woff2。
# 相比 Google Fonts 的 text= 接口，本地裁没有字符数上限（接口在 280 字左右会静默截断，
# 缺的字会回退到系统字体，肉眼几乎看不出来，但字号与字重会和界面其余文字不一致）。
# 依赖：pip install fonttools brotli
# 用法（项目根目录）：python tools/make-font-subset.py
import sys
from pathlib import Path

from fontTools.ttLib import TTFont
from fontTools.varLib import instancer
from fontTools import subset

root = Path(__file__).resolve().parent.parent
src = root / ".cache" / "NotoSansSC-var.ttf"
charset = root / ".cache" / "charset.txt"

if not src.exists():
    sys.exit(f"缺少字体源文件：{src}（从 Google Fonts 仓库 ofl/notosanssc 下载 NotoSansSC[wght].ttf 放到该路径）")
if not charset.exists():
    sys.exit(f"缺少字表：{charset}（先跑 node tools/make-font-subset.mjs）")

text = charset.read_text(encoding="utf-8").strip()
if not text:
    sys.exit("字表为空")

for weight in (400, 700):
    font = TTFont(src)
    instancer.instantiateVariableFont(font, {"wght": weight}, inplace=True, updateFontNames=True)

    opts = subset.Options()
    opts.flavor = "woff2"
    opts.name_IDs = ["*"]
    opts.name_languages = ["*"]
    opts.notdef_outline = True
    opts.recalc_bounds = True
    opts.recalc_timestamp = False
    opts.drop_tables += ["DSIG"]

    sub = subset.Subsetter(options=opts)
    sub.populate(text=text)
    sub.subset(font)

    out = root / "src" / "assets" / f"hansans-{weight}.woff2"
    before = out.stat().st_size if out.exists() else 0
    font.flavor = "woff2"
    font.save(out)
    print(f"hansans-{weight}.woff2  {before} -> {out.stat().st_size} B")

print(f"字表 {len(text)} 字")
