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
  long long sum = 0;
  long long i = 0;
  goto block1;
block1:
  _Bool t0 = i < 5;
  if (t0) goto block2; else goto block4;
block2:
  long long t1 = sum + i;
  sum = t1;
  goto block3;
block3:
  long long t2 = i + 1;
  i = t2;
  goto block1;
block4:
  print(sum);
  long long total = 0;
  long long j = 1;
  goto block5;
block5:
  _Bool t4 = j <= 5;
  if (t4) goto block6; else goto block8;
block6:
  long long t5 = total + j;
  total = t5;
  goto block7;
block7:
  long long t6 = j + 1;
  j = t6;
  goto block5;
block8:
  print(total);
  long long evens = 0;
  long long k = 0;
  goto block9;
block9:
  _Bool t8 = k < 10;
  if (t8) goto block10; else goto block12;
block10:
  long long t9 = k % 2;
  _Bool t10 = t9 == 1;
  if (t10) goto block13; else goto block14;
block11:
  long long t13 = k + 1;
  k = t13;
  goto block9;
block12:
  print(evens);
  long long nested = 0;
  long long a = 2;
  goto block19;
block13:
  goto block11;
block14:
  goto block15;
block15:
  _Bool t11 = k == 8;
  if (t11) goto block16; else goto block17;
block16:
  goto block12;
block17:
  goto block18;
block18:
  long long t12 = evens + k;
  evens = t12;
  goto block11;
block19:
  _Bool t15 = a < 4;
  if (t15) goto block20; else goto block22;
block20:
  long long b = 3;
  goto block23;
block21:
  long long t20 = a + 1;
  a = t20;
  goto block19;
block22:
  print(nested);
  return 0;
block23:
  _Bool t16 = b < 5;
  if (t16) goto block24; else goto block26;
block24:
  long long t17 = a * b;
  long long t18 = nested + t17;
  nested = t18;
  goto block25;
block25:
  long long t19 = b + 1;
  b = t19;
  goto block23;
block26:
  goto block21;
  return 0;
}

