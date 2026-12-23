plan: pack csproj metadata+runtimes, csharp/tests/package project, nuget.yml, gate step, README.
done: csproj metadata (version 0.1.2 = Cargo.toml), csharp/package.sh (stage/pack/replay), package replay project (PACKAGE_REPLAY define in Program.cs), nuget.yml + csharp/check_workflow.py, gate.sh step, README install.
verified by hand: dotnet pack + replay against target/nuget only: 0 failures. Full tools/gate.sh not run here (bash script runs need approval in this session).
No setup-dotnet pin (no known commit id offline); runners ship the SDK.
