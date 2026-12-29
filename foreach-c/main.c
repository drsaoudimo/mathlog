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

long long main() {
block0:
  const char* t0[] = { "apple", "banana", "cherry" };
  const char* fruits[] = { "apple", "banana", "cherry" };
  const char* f = "";
  long long __ml_idx_1 = 0;
  goto block1;
block1:
  long long t1 = (long long)(sizeof(fruits) / sizeof((fruits)[0]));
  _Bool t2 = __ml_idx_1 < t1;
  if (t2) goto block2; else goto block4;
block2:
  const char* t3 = fruits[__ml_idx_1];
  f = t3;
  printf("%s\n", f);
  goto block3;
block3:
  long long t5 = __ml_idx_1 + 1;
  __ml_idx_1 = t5;
  goto block1;
block4:
  long long sum = 0;
  long long t6[] = { 1, 2, 3, 4, 5, 6, 7, 8 };
  long long n = 0;
  long long __ml_idx_5 = 0;
  goto block5;
block5:
  long long t7 = (long long)(sizeof(t6) / sizeof((t6)[0]));
  _Bool t8 = __ml_idx_5 < t7;
  if (t8) goto block6; else goto block8;
block6:
  long long t9 = (double)t6[__ml_idx_5];
  n = t9;
  long long t10 = n % 2;
  _Bool t11 = t10 == 1;
  if (t11) goto block9; else goto block10;
block7:
  long long t14 = __ml_idx_5 + 1;
  __ml_idx_5 = t14;
  goto block5;
block8:
  print(sum);
  return 0;
block9:
  goto block7;
block10:
  goto block11;
block11:
  _Bool t12 = n > 6;
  if (t12) goto block12; else goto block13;
block12:
  goto block8;
block13:
  goto block14;
block14:
  long long t13 = sum + n;
  sum = t13;
  goto block7;
  return 0;
}

