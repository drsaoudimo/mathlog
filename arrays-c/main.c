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
  long long t0[] = { 1, 2, 3, 4 };
  long long numbers[] = { 1, 2, 3, 4 };
  double t1 = (long long)0;
  long long total = t1;
  double t2 = (long long)0;
  long long i = t2;
  goto block1;
block1:
  long long t3 = (long long)(sizeof(numbers) / sizeof((numbers)[0]));
  _Bool t4 = i < t3;
  if (t4) goto block2; else goto block3;
block2:
  long long t5 = (double)numbers[i];
  long long t6 = total + t5;
  total = t6;
  long long t7 = i + 1;
  i = t7;
  goto block1;
block3:
  print(total);
  return 0;
  return 0;
}

