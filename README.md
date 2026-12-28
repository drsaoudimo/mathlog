# Mathlog — نواة Bootstrap

هذه بداية تنفيذ **Mathlog** بلغة Rust داخل حزمة مستقلة وبلا اعتماديات خارجية.
النواة الحالية مفسّر Bootstrap مع Semantic Analysis وType Checker وتوليد MIR
أولي؛ وليست مترجماً Native أو Self-Hosted Compiler مكتملاً.

## التشغيل

```sh
cd packages/mathlog
cargo test
cargo run --bin mlc -- check examples/hello.mlog
cargo run --bin mlc -- mir examples/hello.mlog
cargo run --bin mlc -- run examples/hello.mlog
cargo run --bin mlc -- run examples/factorial.mlog
cargo run --bin mlc -- run examples/arrays.mlog
cargo run --bin mlrepl
```

- `mlc check`: parsing ثم Semantic Analysis ثم Type Checking ثم lowering إلى MIR.
- `mlc mir`: prints the resulting Mathlog IR.
- `mlc run`: executes through the bootstrap interpreter after the same front end.
- الحزمة لا تحتاج إلى crates.io.

> في الصندوق الضيق الحالي، حزمة `rustc-bin` لا تضمّن `rust-lld`؛ إذا ظهر خطأ
> linker، يمكن تشغيل الاختبارات مع:
>
> ```sh
> export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS='-C linker-features=-lld'
> ```

هذا workaround خاص ببيئة البناء، وليس جزءاً من دلالات Mathlog.

## ما هو منفّذ فعلاً

- Lexer مع Source byte spans وتعليقات `//` و`/* */` وتحقق من literals.
- Parser وAST للدوال، `let`/`let mut`، الشروط، `while`، `return`،
  `break`/`continue`، المصفوفات، الاستدعاءات والفهرسة.
- Semantic Analysis: جمع توقيعات الدوال، كشف التكرار مع موقع التعريف السابق،
  التحقق من سياق `return` و`break` و`continue`، و`always_returns` Conservative
  للدوال التي تصرّح بنوع عائد.
- Type Checker: نطاقات ورموز، أنواع Expressions، Arrays متجانسة، استدعاءات,
  تحويلات محققة، وقواعد Numeric promotion ومنع الخلط الضمني Integer/Float.
- MIR أولي: Basic Blocks، Operands، Convert، Binary، Call، Array، Index،
  Branch/Jump/Return، وPhi للمحافظة على Short-circuit لـ `&&` و`||`.
- مفسّر مع recursion وقراءة المصفوفات و`print` و`print_raw` و`len`.
- التحقق من integer overflow، القسمة على صفر، وحدود المصفوفة.
- تدقيق A1 لـ Gram وtrace وdeterminant وrank/nullity وcharacteristic
  polynomial باستخدام حساب صحيح محقّق.

## الدلالات الأولية

- Literal العدد الصحيح غير المصرح بنوعه يكون `i32` عندما fits، وإلا `i64`.
- العمليات بين الأنواع الصحيحة ترفع النوع وفق قاعدة محددة، مع checked arithmetic.
- لا يُسمح بخليط Integer/Float في arithmetic أو المقارنات بصورة ضمنية؛ التحويل
  عند TYPE annotations وparameters صريح ومحقق.
- `let` افتراضي immutable، و`let mut` يسمح بالتعيين. التعيين يحافظ على نوع
  Binding ولا يحوّل Integer إلى `f64` بصورة ضمنية.
- `main` يُستدعى تلقائياً إذا كان موجوداً بعد تسجيل الدوال وتنفيذ التصاريح العامة.
- كل AST يحمل Span للربط بأخطاء المصدر؛ REPL يحتفظ بالتعاريف بين الأسطر.
- `Type` مملوك (`Clone`) وليس `Copy` ليصبح قادراً على تمثيل Arrays وGenerics
  المستقبلية؛ جدول `TypeId` Interning يبقى تحسيناً لاحقاً عند حدود MIR.

## القوابم (multi-target) — المرحلة 2

مجرى واحد (MIR) وقاعدة إخراج مشتركة في `src/mir_backend.rs` (trait `Backend`)
تنتج الآن قابمين مختبرين:

- `c`: C → gcc → executable (Linux/macOS، وWindows عبر MinGW).
- `js`: JavaScript → Node أو متصفح (يُنتج `app.js` + `index.html`).

```sh
cargo run --bin mlc -- run examples/adhan.mlog --target c
cargo run --bin mlc -- run examples/adhan.mlog --target js
cargo run --bin mlc -- build examples/adhan.mlog --target js -o build/adhan --run
cargo run --bin mljs -- build examples/hello.mlog -o build/hello-web
```

- `mlc run` بلا `--target` يبقى على المفسّر (bootstrap).
- `tests/backends.rs` يُجبر كل مثال في `examples/` على إنتاج الخروج نفسه
  في الثلاثة (مفسّر / C / JS) — أي انحراف في قابم يفشل الاختبار.
- إضافة قابم جديد (Kotlin/Android، C#/Windows، raylib) = تطبيق `Backend`
  فقط: نوع الإخراج، التعليمة، الحالة العامة، phi، والجداول. لا يتغيّر المترجم.

## ما لم يُنفّذ بعد

LLVM Backend، Self-hosting، Ownership/Borrow Checker الكامل، تخزين Struct/Enum/Match
في MIR (المفسّر يدعمهما)، Generics، Async، Macros، FFI، AI/Game runtimes، LSP،
Debugger وDWARF ما زالت خارج هذه البداية. Modules و`use` غير منفّذين بعد.
لم يكتمل optimizer ولا lowering إلى LLVM. تجميع عدة أخطاء في Diagnostic واحد
لا يزال لاحقاً.

## A1 reference policy

مصفوفة A1 وGram مضمّنان كقيم ثابتة في `src/a1.rs`. لا يجوز تعديلها دون مرجع
مراجع جديد وبصمة SHA-256. determinant يستخدم modular arithmetic وCRT مع التحقق
من حد Hadamard؛ rank يُستنبط من nonzero determinant وليس مجرد نسخ القيمة.
التدقيق الحالي لا يغني عن اختبارات Kernel/Projector/Lattice/Spectral المستقلة.

## الترخيص والمساهمات

لم يُحسم ترخيص المشروع بعد. لا تُقبل مساهمات خارجية اعتماداً على هذه النواة
قبل إضافة LICENSE وسياسة إصدارات واضحة.
