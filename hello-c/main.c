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
  double x = 25.5;
  double y = 10.5;
  double t0 = x * y;
  print(t0);
  return 0;
  return 0;
}

