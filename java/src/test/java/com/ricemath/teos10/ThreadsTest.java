package com.ricemath.teos10;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;

/** Calls the methods from 4 threads and compares each result with the single-thread result. */
public final class ThreadsTest {
    private ThreadsTest() {
    }

    /**
     * Runs the threads.
     *
     * @param args not used
     * @throws InterruptedException when a join is interrupted
     */
    public static void main(String[] args) throws InterruptedException {
        double[] want = new double[4];
        for (int i = 0; i < 4; i++) {
            want[i] = Teos10.rhoT(30.0 + i, 5.0 + i, 100.0 * i);
        }
        AtomicInteger bad = new AtomicInteger();
        List<Thread> threads = new ArrayList<>();
        for (int k = 0; k < 4; k++) {
            final int id = k;
            Thread t = new Thread(() -> {
                for (int n = 0; n < 2000; n++) {
                    double v = Teos10.rhoT(30.0 + id, 5.0 + id, 100.0 * id);
                    if (v != want[id]) {
                        bad.incrementAndGet();
                    }
                    try {
                        Teos10.rhoT(-1.0, 5.0, 0.0);
                        bad.incrementAndGet();
                    } catch (Teos10Exception e) {
                        if (e.kind() != ErrorKind.INVALID_INPUT) {
                            bad.incrementAndGet();
                        }
                    }
                }
            });
            threads.add(t);
            t.start();
        }
        for (Thread t : threads) {
            t.join();
        }
        System.out.println("ThreadsTest: 4 threads, " + bad.get() + " wrong results");
        if (bad.get() != 0) {
            System.exit(1);
        }
    }
}
