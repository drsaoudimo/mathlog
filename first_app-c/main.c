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

_Bool is_divisible(long long n, long long d) {
block0:
  long long t0 = n % d;
  _Bool t1 = t0 == 0;
  return t1;
  return 0;
}

long long main() {
block0:
  long long i = 1;
  goto block1;
block1:
  _Bool t0 = i <= 30;
  if (t0) goto block2; else goto block4;
block2:
  _Bool t1 = is_divisible(i, 15);
  if (t1) goto block5; else goto block6;
block3:
  long long t8 = i + 1;
  i = t8;
  goto block1;
block4:
  return 0;
block5:
  printf("%s\n", "FizzBuzz");
  goto block7;
block6:
  _Bool t3 = is_divisible(i, 3);
  if (t3) goto block8; else goto block9;
block7:
  goto block3;
block8:
  printf("%s\n", "Fizz");
  goto block10;
block9:
  _Bool t5 = is_divisible(i, 5);
  if (t5) goto block11; else goto block12;
block10:
  goto block7;
block11:
  printf("%s\n", "Buzz");
  goto block13;
block12:
  print(i);
  goto block13;
block13:
  goto block10;
  return 0;
}

