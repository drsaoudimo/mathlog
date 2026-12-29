#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdbool.h>
#include <math.h>

static char* ml_concat(const char* a, const char* b) {
    size_t la = strlen(a), lb = strlen(b);
    char* r = (char*)malloc(la + lb + 1);
    if (!r) return NULL;
    memcpy(r, a, la); memcpy(r + la, b, lb + 1);
    return r;
  }

static void print(double v) { if (v == (double)(long long)v && fabs(v) < 1e15) printf("%lld\n", (long long)v); else printf("%g\n", v); }

         /* format_hm: minutes depuis minuit -> "HH:MM" (comme l'interpréteur) */
static const char* format_hm(double minutes) {
    long long m = (long long)minutes % 1440;
    if (m < 0) m += 1440;
    long long h = m / 60, mi = m % 60;
    char* b = (char*)malloc(16);
    if (!b) return "";
    snprintf(b, 16, "%02lld:%02lld", h, mi);
    return b;
  }

_Bool check(_Bool ok, const char* label) {
block0:
  if (ok) goto block1; else goto block2;
block1:
  const char* t0 = ml_concat("OK   ", label);
  printf("%s\n", t0);
  return true;
block2:
  const char* t2 = ml_concat("TODO ", label);
  printf("%s\n", t2);
  return false;
block3:
  return 0;
}

long long main() {
block0:
  const char* t0[] = { "mathlog for-loop (lexer .. parser .. MIR)", "first app: FizzBuzz 1..30 with helper", "GitHub commit & push (drsaoudimo/face-ads)", "YouTube uploader (idempotent, quota-aware)" };
  const char* programs[] = { "mathlog for-loop (lexer .. parser .. MIR)", "first app: FizzBuzz 1..30 with helper", "GitHub commit & push (drsaoudimo/face-ads)", "YouTube uploader (idempotent, quota-aware)" };
  const char* t1[] = { "language design & semantics", "compiler / interpreter pipelines", "web deployment (Vercel)", "media automation" };
  const char* skills[] = { "language design & semantics", "compiler / interpreter pipelines", "web deployment (Vercel)", "media automation" };
  printf("%s\n", "== Programs ==");
  long long i = 0;
  goto block1;
block1:
  long long t3 = (long long)(sizeof(programs) / sizeof((programs)[0]));
  _Bool t4 = i < t3;
  if (t4) goto block2; else goto block4;
block2:
  const char* t5 = programs[i];
  const char* t6 = ml_concat("- ", t5);
  printf("%s\n", t6);
  goto block3;
block3:
  long long t8 = i + 1;
  i = t8;
  goto block1;
block4:
  printf("%s\n", "== Skills ==");
  i = 0;
  goto block5;
block5:
  long long t10 = (long long)(sizeof(skills) / sizeof((skills)[0]));
  _Bool t11 = i < t10;
  if (t11) goto block6; else goto block8;
block6:
  const char* t12 = skills[i];
  const char* t13 = ml_concat("- ", t12);
  printf("%s\n", t13);
  goto block7;
block7:
  long long t15 = i + 1;
  i = t15;
  goto block5;
block8:
  printf("%s\n", "== Requirements ==");
  long long done = 0;
  _Bool t17 = check(true, "for-loop implemented in mathlog");
  if (t17) goto block9; else goto block10;
block9:
  long long t18 = done + 1;
  done = t18;
  goto block11;
block10:
  goto block11;
block11:
  _Bool t19 = check(true, "first app written in mathlog");
  if (t19) goto block12; else goto block13;
block12:
  long long t20 = done + 1;
  done = t20;
  goto block14;
block13:
  goto block14;
block14:
  _Bool t21 = check(true, "GitHub connected & changes pushed");
  if (t21) goto block15; else goto block16;
block15:
  long long t22 = done + 1;
  done = t22;
  goto block17;
block16:
  goto block17;
block17:
  _Bool t23 = check(false, "app deployed on Vercel");
  if (t23) goto block18; else goto block19;
block18:
  long long t24 = done + 1;
  done = t24;
  goto block20;
block19:
  goto block20;
block20:
  _Bool t25 = check(false, "YouTube uploads resumed (daily quota)");
  if (t25) goto block21; else goto block22;
block21:
  long long t26 = done + 1;
  done = t26;
  goto block23;
block22:
  goto block23;
block23:
  printf("%s\n", "done: ");
  print(done);
  printf("%s\n", "of 5 requirements");
  return 0;
  return 0;
}

