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
- Parser وAST للدوال، `let`/`let mut`، الشروط، `while`، `for`/`foreach`، `return`،
  `break`/`continue`، المصفوفات، إسناد عناصر المصفوفة (`a[i] = v`)،
  `struct`/`enum`/`match` (مع استخراج payload)، الاستدعاءات والفهرسة.
- Semantic Analysis: جمع توقيعات الدوال، كشف التكرار مع موقع التعريف السابق،
  التحقق من سياق `return` و`break` و`continue`، و`always_returns` Conservative
  للدوال التي تصرّح بنوع عائد.
- Type Checker: نطاقات ورموز، أنواع Expressions، Arrays متجانسة، استدعاءات،
  تحويلات محققة، فحص `struct`/`enum`/`match`، وقواعد Numeric promotion ومنع
  الخلط الضمني Integer/Float.
- MIR أولي: Basic Blocks، Operands، Convert، Binary، Call، Array، Index،
  IndexAssign، Struct، Enum، Field، FieldAssign، EnumTest، Branch/Jump/Return،
  وPhi للمحافظة على Short-circuit لـ `&&` و`||`.
- مفسّر مع recursion وقراءة/تعديل المصفوفات و`print` و`print_raw` و`len`،
  ودوال السلاسل (`char_at`, `str_slice`, `str_contains`)، بالإضافة إلى دوال
  رياضية مدمجة (`sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `sqrt`, `abs`,
  `pi`, `floor`, `ceil`, `round`, `format_hm`).
- تحويل النوع الصريح `as` (مثل `n as f64` أو `big as i32`) عبر خط الأنابيب كاملاً.
- استيراد الملفات عبر `use "path/to/file.mlog";` في `load_program` و`mlc` و`mlnative`.
- أول نواة مكتبة قياسية بلغة Mathlog نفسها في `stdlib/core.mlog`.
- خطوات أولية نحو Self-hosting: `examples/mini_lexer.mlog`،
  `examples/mini_parser.mlog`، و`examples/mini_eval.mlog`.
- التحقق من integer overflow، القسمة على صفر، وحدود المصفوفة.
- إعلان `module name;` يُحلَّل ويُخزَّن في `Program.module` (كإعلان اسمي فقط حالياً).
- تدقيق A1 لـ Gram وtrace وdeterminant وrank/nullity وcharacteristic
  polynomial باستخدام حساب صحيح محقّق.

## الأدوات التنفيذية (`src/bin/`)

- `mlc` (`src/bin/mlc.rs`): واجهة سطر الأوامر (`check` / `mir` / `run`).
- `mlrepl` (`src/bin/mlrepl.rs`): REPL تفاعلي يحتفظ بالتعاريف بين الأسطر.
- `mlnative` (`src/bin/mlnative.rs`): Backend تجريبي يحوّل MIR النصي إلى C ثم
  `gcc` (غير مصرّح به كـ `[[bin]]` في `Cargo.toml`).
- `mlwasm` (`src/bin/mlwasm.rs`): نقطة دخول تجريبية لـ WASM (`ml_run`)
  (غير مصرّح بها في `Cargo.toml`).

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

## ما لم يُنفّذ بعد

LLVM Backend كامل، Native executables مكتملة (يوجد `mlnative` تجريبي فقط)،
Self-hosting، Ownership/Borrow Checker الكامل، Async، Macros، FFI،
AI/Game runtimes، LSP، Debugger وDWARF ما زالت خارج هذه البداية.
نظام الوحدات متعددة الملفات و`use` غير منفّذين بعد (إعلان `module name;` يُحلَّل
اسمياً فقط). لم يكتمل بعد optimizer أو lowering إلى LLVM، ولا توجد Benchmark
تثبت أي تحسين لأداء A1. تجميع عدة أخطاء في Diagnostic واحد لا يزال لاحقاً.

## A1 reference policy

مصفوفة A1 وGram مضمّنان كقيم ثابتة في `src/a1.rs`. لا يجوز تعديلها دون مرجع
مراجع جديد وبصمة SHA-256. determinant يستخدم modular arithmetic وCRT مع التحقق
من حد Hadamard؛ rank يُستنبط من nonzero determinant وليس مجرد نسخ القيمة.
التدقيق الحالي لا يغني عن اختبارات Kernel/Projector/Lattice/Spectral المستقلة.

## الترخيص والمساهمات

لم يُحسم ترخيص المشروع بعد. لا تُقبل مساهمات خارجية اعتماداً على هذه النواة
قبل إضافة LICENSE وسياسة إصدارات واضحة.
