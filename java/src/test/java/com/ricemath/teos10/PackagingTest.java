package com.ricemath.teos10;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;
import org.w3c.dom.Document;

/** Offline checks of Maven metadata and the release workflow. */
public final class PackagingTest {
    private PackagingTest() {
    }

    private static void require(boolean condition, String message) {
        if (!condition) {
            throw new AssertionError(message);
        }
    }

    /**
     * Checks the POM and workflow without Maven or downloads.
     * @param args not used
     * @throws Exception if a file cannot be read or the POM is not well formed
     */
    public static void main(String[] args) throws Exception {
        var factory = DocumentBuilderFactory.newInstance();
        factory.setFeature(XMLConstants.FEATURE_SECURE_PROCESSING, true);
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_DTD, "");
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_SCHEMA, "");
        Document pom = factory.newDocumentBuilder().parse(Path.of("java/pom.xml").toFile());
        var xpath = javax.xml.xpath.XPathFactory.newInstance().newXPath();
        String version = xpath.evaluate("/project/version", pom);
        String cargo = Files.readString(Path.of("Cargo.toml"));
        require(cargo.contains("\nversion = \"" + version + "\"\n"), "POM/Cargo version mismatch");
        require(xpath.evaluate("/project/groupId", pom).equals("com.ricemath"), "groupId");
        require(xpath.evaluate("/project/artifactId", pom).equals("ricemath-teos10"), "artifactId");
        for (String field : List.of("name", "description", "url", "developers/developer/name",
                "scm/connection", "scm/developerConnection", "scm/url")) {
            require(!xpath.evaluate("/project/" + field, pom).isBlank(), "missing " + field);
        }
        require(xpath.evaluate("/project/url", pom).equals("https://ricemath.com"), "project url");
        for (String license : List.of("MIT", "Apache-2.0")) {
            require(!xpath.evaluate("/project/licenses/license[name='" + license + "']/url", pom).isBlank(),
                    "missing license " + license);
        }
        require(pom.getElementsByTagName("dependency").getLength() == 0, "no dependencies");
        for (String plugin : List.of("maven-source-plugin", "maven-javadoc-plugin")) {
            require(!xpath.evaluate("//plugin[artifactId='" + plugin + "']/executions/execution/goals/goal", pom)
                    .isBlank(), "missing attached artifact: " + plugin);
        }
        String workflow = Files.readString(Path.of(".github/workflows/maven.yml"));
        require(workflow.contains("tags: ['v*']"), "only v tags trigger publication");
        require(workflow.contains("workflow_dispatch:"), "manual build trigger");
        String packageStep = workflow.substring(
                workflow.indexOf("      - name: Check version and package all native libraries"));
        packageStep = packageStep.substring(0, packageStep.indexOf("      - uses:"));
        require(packageStep.contains("python3 -I java/check_version.py"), "package version program");
        require(!packageStep.contains("GITHUB_EVENT_NAME"), "package version checks use the ref type");
        require(packageStep.contains("assert len(list(Path('java/src/main/resources/native').glob('*/*'))) == 5"),
                "package must contain five native libraries");
        require(packageStep.contains("mvn -B -f java/pom.xml -DskipTests package"), "Maven package command");
        String publish = workflow.substring(workflow.indexOf("\n  publish:"));
        require(publish.contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')"),
                "publish must require a v tag push");
        require(publish.contains("environment: maven-central"), "publish environment");
        require(publish.contains("already on Maven Central") && publish.contains("Missing Maven Central secret"),
                "duplicate and missing credential diagnostics");
        String c = Files.readString(Path.of(".github/workflows/c-release.yml"));
        // Distinct baseline targets of the C workflow. Level entries and Windows on ARM64 are not shipped by Java.
        java.util.Set<String> targets = new java.util.TreeSet<>();
        String current = null;
        for (String raw : c.lines().toList()) {
            String line = raw.strip();
            if (line.startsWith("- target:")) {
                current = line.substring("- target:".length()).strip();
            } else if (line.startsWith("level:") && current != null) {
                if (line.substring("level:".length()).strip().equals("baseline")
                        && !current.equals("aarch64-pc-windows-msvc")) {
                    targets.add(current);
                }
                current = null;
            }
        }
        require(!targets.isEmpty(), "no baseline target in the C workflow");
        java.util.Set<String> nativeTargets = new java.util.TreeSet<>();
        for (String line : workflow.lines().filter(line -> line.strip().startsWith("- target:")).toList()) {
            nativeTargets.add(line.strip().substring("- target:".length()).strip());
        }
        require(nativeTargets.equals(targets), "native targets " + nativeTargets + " differ from C baseline targets " + targets);
        for (String line : workflow.lines().filter(line -> line.contains("uses:")).toList()) {
            require(line.matches("\\s*-?\\s*uses: (actions|dtolnay)/[a-z-]+@[0-9a-f]{40} # .+"),
                    "unpinned action or external workflow: " + line);
        }
        System.out.println("PackagingTest: ok (POM metadata, version, workflow matrix and publication guards)");
    }
}
