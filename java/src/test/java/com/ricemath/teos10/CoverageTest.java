package com.ricemath.teos10;

import java.io.IOException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Fails when a function of the C header has no Java method and no named reason. */
public final class CoverageTest {
    private static final Map<String, String> EXCEPTIONS = Map.of(
            "rm_teos10_error_kind", "status codes do not go back to the caller",
            "rm_teos10_error_kind_name", "status codes do not go back to the caller");

    private CoverageTest() {
    }

    private static String camel(String s) {
        String[] parts = s.split("_");
        StringBuilder b = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            b.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return b.toString();
    }

    /**
     * Runs the coverage check.
     *
     * @param args not used
     * @throws IOException when the header or the page cannot be read
     */
    public static void main(String[] args) throws IOException {
        String header = Files.readString(Path.of("capi/include/ricemath_teos10.h"));
        String page = Files.readString(Path.of("java/README.md"));
        Matcher m = Pattern.compile("^(?:int32_t|const char \\*) (rm_teos10_\\w+)\\(([^)]*)\\);",
                Pattern.MULTILINE).matcher(header);
        List<String> missing = new ArrayList<>();
        int count = 0;
        while (m.find()) {
            count++;
            String name = m.group(1);
            if (EXCEPTIONS.containsKey(name)) {
                if (!page.contains(name)) {
                    missing.add(name + ": the reason is not named in java/README.md");
                }
                continue;
            }
            // The number forms of this language come with their own task.
            boolean form = false;
            for (String ending : new String[] {"_ratio", "_i64"}) {
                if (name.endsWith(ending)) {
                    String plain = camel(name.substring("rm_teos10_".length(), name.length() - ending.length()));
                    for (Method method : Teos10.class.getMethods()) {
                        form |= method.getName().equals(plain);
                    }
                }
            }
            if (form) {
                continue;
            }
            boolean f32 = name.endsWith("_f32");
            String base = name.substring("rm_teos10_".length(), name.length() - (f32 ? 4 : 0));
            boolean found = false;
            for (Method method : Teos10.class.getMethods()) {
                if (!method.getName().equals(camel(base))) {
                    continue;
                }
                boolean hasFloat = false;
                for (Class<?> t : method.getParameterTypes()) {
                    hasFloat |= t == float.class || t == float[].class;
                }
                // A method without a float argument is the f64 form; version() has no argument.
                boolean noFloatArg = !hasFloat;
                found |= f32 ? hasFloat : noFloatArg;
            }
            if (!found) {
                missing.add(name);
            }
        }
        System.out.println("CoverageTest: " + count + " C functions, " + missing.size() + " missing");
        if (count < 180 || !missing.isEmpty()) {
            for (String s : missing) {
                System.out.println("MISSING " + s);
            }
            System.exit(1);
        }
    }
}
