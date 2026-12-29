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

_Bool is_leap(long long y) {
block0:
  _Bool t2 = false;
  long long t0 = y % 4;
  _Bool t1 = t0 == 0;
  if (t1) goto block1; else goto block2;
block1:
  long long t3 = y % 100;
  _Bool t4 = t3 != 0;
  goto block2;
block2:
  _Bool t5 = true;
  if (t2) goto block4; else goto block3;
block3:
  long long t6 = y % 400;
  _Bool t7 = t6 == 0;
  goto block4;
block4:
  return t5;
  return 0;
}

long long day_of_year(long long y, long long m, long long d) {
block0:
  long long t0[] = { 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31 };
  long long dim[] = { 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31 };
  long long doy = d;
  double t1 = (long long)0;
  long long i = t1;
  goto block1;
block1:
  long long t2 = m - 1;
  _Bool t3 = i < t2;
  if (t3) goto block2; else goto block3;
block2:
  long long t4 = (double)dim[i];
  long long t5 = doy + t4;
  doy = t5;
  long long t6 = i + 1;
  i = t6;
  goto block1;
block3:
  _Bool t8 = false;
  _Bool t7 = is_leap(y);
  if (t7) goto block4; else goto block5;
block4:
  _Bool t9 = m > 2;
  goto block5;
block5:
  if (t8) goto block6; else goto block7;
block6:
  long long t10 = doy + 1;
  doy = t10;
  goto block8;
block7:
  goto block8;
block8:
  return doy;
  return 0;
}

double hour_angle(double zenith_deg, double lat_rad, double decl_rad) {
block0:
  double t0 = M_PI;
  double t1 = t0 / 180;
  double t2 = zenith_deg * t1;
  double z_rad = t2;
  double t3 = cos(z_rad);
  double t4 = sin(lat_rad);
  double t5 = sin(decl_rad);
  double t6 = t4 * t5;
  double t7 = t3 - t6;
  double t8 = cos(lat_rad);
  double t9 = cos(decl_rad);
  double t10 = t8 * t9;
  double t11 = t7 / t10;
  double cos_h = t11;
  double c = cos_h;
  _Bool t12 = cos_h > 1;
  if (t12) goto block1; else goto block2;
block1:
  c = 1;
  goto block3;
block2:
  goto block3;
block3:
  double t13 = -1;
  _Bool t14 = cos_h < t13;
  if (t14) goto block4; else goto block5;
block4:
  double t15 = -1;
  c = t15;
  goto block6;
block5:
  goto block6;
block6:
  double t16 = acos(c);
  double t17 = M_PI;
  double t18 = 180 / t17;
  double t19 = t16 * t18;
  return t19;
  return 0;
}

long long adhan(long long year, long long month, long long day, double lat, double lon, double tz, double fajr_deg, double isha_deg, double asr_factor) {
block0:
  long long t0 = day_of_year(year, month, day);
  long long doy_i = t0;
  double t1 = (double)doy_i;
  double doy = t1;
  double t2 = M_PI;
  double t3 = 2 * t2;
  double t4 = t3 / 365;
  double t5 = doy - 1;
  double t6 = t4 * t5;
  double gamma = t6;
  double t7 = cos(gamma);
  double t8 = 0.399912 * t7;
  double t9 = 0.006918 - t8;
  double t10 = sin(gamma);
  double t11 = 0.070257 * t10;
  double t12 = t9 + t11;
  double t13 = 2 * gamma;
  double t14 = cos(t13);
  double t15 = 0.006758 * t14;
  double t16 = t12 - t15;
  double t17 = 2 * gamma;
  double t18 = sin(t17);
  double t19 = 0.000907 * t18;
  double t20 = t16 + t19;
  double t21 = 3 * gamma;
  double t22 = cos(t21);
  double t23 = 0.002697 * t22;
  double t24 = t20 - t23;
  double t25 = 3 * gamma;
  double t26 = sin(t25);
  double t27 = 0.00148 * t26;
  double t28 = t24 + t27;
  double decl = t28;
  double t29 = cos(gamma);
  double t30 = 0.001868 * t29;
  double t31 = 0.000075 + t30;
  double t32 = sin(gamma);
  double t33 = 0.032077 * t32;
  double t34 = t31 - t33;
  double t35 = 2 * gamma;
  double t36 = cos(t35);
  double t37 = 0.014615 * t36;
  double t38 = t34 - t37;
  double t39 = 2 * gamma;
  double t40 = sin(t39);
  double t41 = 0.040849 * t40;
  double t42 = t38 - t41;
  double t43 = 229.18 * t42;
  double eqtime = t43;
  double t44 = M_PI;
  double t45 = t44 / 180;
  double t46 = lat * t45;
  double lat_rad = t46;
  double t47 = 4 * lon;
  double t48 = 720 - t47;
  double t49 = t48 - eqtime;
  double t50 = tz * 60;
  double t51 = t49 + t50;
  double solar_noon = t51;
  double t52 = solar_noon + 1;
  double dhuhr = t52;
  double t53 = M_PI;
  double t54 = t53 / 2;
  double t55 = t54 - lat_rad;
  double t56 = t55 + decl;
  double noon_alt = t56;
  _Bool t57 = lat_rad < decl;
  if (t57) goto block1; else goto block2;
block1:
  double t58 = M_PI;
  double t59 = t58 / 2;
  double t60 = t59 + lat_rad;
  double t61 = t60 - decl;
  noon_alt = t61;
  goto block3;
block2:
  goto block3;
block3:
  double t62 = tan(noon_alt);
  double tan_noon = t62;
  double t63 = asr_factor * tan_noon;
  double t64 = t63 + 1;
  double t65 = tan_noon / t64;
  double t66 = atan(t65);
  double alpha_asr = t66;
  double t67 = M_PI;
  double t68 = 180 / t67;
  double t69 = alpha_asr * t68;
  double t70 = 90 - t69;
  double asr_zenith = t70;
  double t71 = hour_angle(asr_zenith, lat_rad, decl);
  double t72 = t71 * 4;
  double t73 = solar_noon + t72;
  double asr = t73;
  double t74 = hour_angle(90.833, lat_rad, decl);
  double t75 = t74 * 4;
  double t76 = solar_noon + t75;
  double maghrib = t76;
  double t77 = 90 + fajr_deg;
  double t78 = hour_angle(t77, lat_rad, decl);
  double t79 = t78 * 4;
  double t80 = solar_noon - t79;
  double fajr = t80;
  double t81 = 90 + isha_deg;
  double t82 = hour_angle(t81, lat_rad, decl);
  double t83 = t82 * 4;
  double t84 = solar_noon + t83;
  double isha = t84;
  const char* t85 = format_hm(fajr);
  const char* t86 = ml_concat("Fajr: ", t85);
  printf("%s\n", t86);
  const char* t88 = format_hm(dhuhr);
  const char* t89 = ml_concat("Dhuhr: ", t88);
  printf("%s\n", t89);
  const char* t91 = format_hm(asr);
  const char* t92 = ml_concat("Asr: ", t91);
  printf("%s\n", t92);
  const char* t94 = format_hm(maghrib);
  const char* t95 = ml_concat("Maghrib: ", t94);
  printf("%s\n", t95);
  const char* t97 = format_hm(isha);
  const char* t98 = ml_concat("Isha: ", t97);
  printf("%s\n", t98);
  return 0;
}

long long main() {
block0:
  double t0 = (long long)2026;
  double t1 = (long long)12;
  double t2 = (long long)28;
adhan(t0, t1, t2, 30.0444, 31.2357, 2, 18, 17, 1);
  return 0;
  return 0;
}

