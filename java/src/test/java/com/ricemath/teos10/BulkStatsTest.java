package com.ricemath.teos10;

/** The second bulk function returns statistics that the C library calculates; the first is unchanged. */
public final class BulkStatsTest {
    private static final double[] SA = {35, 34, -1, 36, 35, 33.5, 35.5, 20};
    private static final double[] CT = {10, 2, 10, 20, 10, 5, 15, 0};
    private static final double[] P = {0, 1000, 0, 4000, 0, 500, 2000, 10};

    private BulkStatsTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            System.out.println("FAIL " + what);
            System.exit(1);
        }
    }

    private static boolean near(double a, double b) {
        return Math.abs(a - b) <= 1e-9 * Math.max(1.0, Math.abs(b));
    }

    private static boolean throwsIllegal(Runnable r) {
        try {
            r.run();
        } catch (IllegalArgumentException e) {
            return true;
        }
        return false;
    }

    private static double[][] slice(int from, int to) {
        return new double[][] {java.util.Arrays.copyOfRange(SA, from, to), java.util.Arrays.copyOfRange(CT, from, to),
            java.util.Arrays.copyOfRange(P, from, to)};
    }

    /** A two-pass summary of the good rows; it shares no code with the C library. */
    private static BulkStatistics.Summary reference(double[] out, int[] status) {
        long count = 0;
        long failed = 0;
        long minRow = 0;
        long maxRow = 0;
        double sum = 0;
        for (int i = 0; i < out.length; i++) {
            if (status[i] != 0 || Double.isNaN(out[i])) {
                failed++;
                continue;
            }
            if (count == 0 || out[i] < out[(int) minRow]) {
                minRow = i;
            }
            if (count == 0 || out[i] > out[(int) maxRow]) {
                maxRow = i;
            }
            count++;
            sum += out[i];
        }
        double mean = count > 0 ? sum / count : 0;
        double m2 = 0;
        for (int i = 0; i < out.length; i++) {
            if (status[i] == 0 && !Double.isNaN(out[i])) {
                m2 += (out[i] - mean) * (out[i] - mean);
            }
        }
        return new BulkStatistics.Summary(count, failed, mean, m2, minRow, count > 0 ? out[(int) minRow] : 0,
                maxRow, count > 0 ? out[(int) maxRow] : 0);
    }

    private static void same(BulkStatistics.Summary a, BulkStatistics.Summary b, String what) {
        check(a.count() == b.count() && a.failed() == b.failed() && a.minRow() == b.minRow()
                && a.maxRow() == b.maxRow() && a.min() == b.min() && a.max() == b.max()
                && near(a.mean(), b.mean()) && near(a.m2(), b.m2()), what + " " + a + " " + b);
    }

    // Given generated oracle values, when their summaries merge, then a second pass agrees.
    private static void replay() throws java.io.IOException {
        var values = new java.util.ArrayList<Double>();
        var merged = new BulkStatistics.Summary(0, 0, 0, 0, 0, 0, 0, 0);
        for (String line : java.nio.file.Files.readAllLines(java.nio.file.Path.of("tests/data/freezing_air.tsv"))) {
            String[] f = line.split("\t");
            if (f.length != 8 || !f[4].equals("-")) {
                continue;
            }
            check(Bulk.outputCount(f[0]) == 1, "replay output count");
            double value = Double.parseDouble(f[5]);
            long row = values.size();
            values.add(value);
            merged = merged.merge(new BulkStatistics.Summary(1, 0, value, 0, row, value, row, value));
        }
        check(!values.isEmpty(), "summary replay rows");
        same(merged, reference(values.stream().mapToDouble(Double::doubleValue).toArray(),
                new int[values.size()]), "summary replay");
    }

    public static void main(String[] args) throws java.io.IOException {
        replay();
        int n = SA.length;
        double[] out = new double[n];
        int[] st = new int[n];
        BulkOptions all = BulkOptions.NONE.withLimits(1025.0).withHistogram(1000.0, 1050.0, 5)
                .withGroups(new int[] {0, 0, 1, 1, 0, 1, 0, 1}, 2);
        BulkStatistics s = Bulk.callWithStats("rho", slice(0, n), out, st, all);
        same(s.summary(), reference(out, st), "two-pass");
        check(s.summary().failed() == 1 && st[2] == Bulk.STATUS_INVALID_INPUT, "failed row");
        long below = 0;
        long above = 0;
        for (int i = 0; i < n; i++) {
            if (st[i] == 0) {
                if (out[i] < 1025.0) {
                    below++;
                } else {
                    above++;
                }
            }
        }
        check(s.limits()[0].below() == below && s.limits()[0].atOrAbove() == above, "limit");
        long inHist = s.histogram().below() + s.histogram().above();
        for (long c : s.histogram().counts()) {
            inHist += c;
        }
        check(inHist == s.summary().count(), "histogram");
        check(s.groups().length == 2 && s.groups()[0].count() + s.groups()[1].count() == s.summary().count(), "groups");
        check(s.firstRow() == n, "first row");

        // The merge of two parts equals the statistics of the joined input.
        BulkOptions base = BulkOptions.NONE.withLimits(1025.0).withHistogram(1000.0, 1050.0, 5);
        double[] wo = new double[n];
        int[] ws = new int[n];
        BulkStatistics whole = Bulk.callWithStats("rho", slice(0, n), wo, ws, base);
        BulkStatistics a = Bulk.callWithStats("rho", slice(0, 3), new double[3], new int[3], base);
        BulkStatistics b = Bulk.callWithStats("rho", slice(3, n), new double[n - 3], new int[n - 3], base.withFirstRow(3));
        // Given summaries of two parts, when merged, then they equal the joined input.
        same(a.summary().merge(b.summary()), whole.summary(), "summary merge");
        check(Bulk.outputCount("rho") == 1 && Bulk.outputCount("no_such") == -1, "output count");
        BulkStatistics m = a.merge(b);
        same(m.summary(), whole.summary(), "merge");
        check(m.limits()[0].equals(whole.limits()[0]), "merge limit");
        check(java.util.Arrays.equals(m.histogram().counts(), whole.histogram().counts())
                && m.histogram().below() == whole.histogram().below()
                && m.histogram().above() == whole.histogram().above(), "merge histogram");
        BulkStatistics plainStats = Bulk.callWithStats("rho", slice(3, n), new double[n - 3], new int[n - 3],
                BulkOptions.NONE);
        check(throwsIllegal(() -> a.merge(plainStats)), "mismatch");

        // No options: the values equal those of the present function.
        double[] want = new double[n];
        int[] wantSt = new int[n];
        Bulk.call("rho", slice(0, n), want, wantSt);
        double[] got = new double[n];
        int[] gotSt = new int[n];
        Bulk.callWithStats("rho", slice(0, n), got, gotSt, BulkOptions.NONE);
        for (int i = 0; i < n; i++) {
            check(gotSt[i] == wantSt[i] && Double.doubleToLongBits(got[i]) == Double.doubleToLongBits(want[i])
                    || (Double.isNaN(got[i]) && Double.isNaN(want[i]) && gotSt[i] == wantSt[i]), "plain row " + i);
        }

        // Empty input and invalid values.
        BulkStatistics empty = Bulk.callWithStats("rho", new double[][] {{}, {}, {}}, new double[0], new int[0],
                BulkOptions.NONE);
        check(empty.summary().count() == 0 && empty.summary().failed() == 0
                && Double.isNaN(empty.summary().variance()), "empty");
        same(empty.summary().merge(s.summary()), s.summary(), "empty left");
        same(s.summary().merge(empty.summary()), s.summary(), "empty right");
        double[][] bad = {{-1, -2}, {10, 10}, {0, 0}};
        BulkStatistics invalid = Bulk.callWithStats("rho", bad, new double[2], new int[2],
                BulkOptions.NONE.withLimits(1.0));
        check(invalid.summary().count() == 0 && invalid.summary().failed() == 2
                && invalid.limits()[0].below() == 0 && invalid.limits()[0].atOrAbove() == 0, "all invalid");
        check(throwsIllegal(() -> Bulk.callWithStats("no_such", bad, new double[2], new int[2], BulkOptions.NONE)),
                "unknown function");
        check(throwsIllegal(() -> Bulk.callWithStats("rho", new double[][] {{1.0}}, new double[2], new int[2],
                BulkOptions.NONE)), "input count");
        check(throwsIllegal(() -> Bulk.callWithStats("rho", bad, new double[2], new int[2],
                BulkOptions.NONE.withHistogram(2.0, 1.0, 3))), "bad histogram");
        System.out.println("BulkStatsTest ok");
    }
}
