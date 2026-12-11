using System;
using System.Collections.Generic;
using System.Linq;

namespace pathofexile2injector;

public static class BuildInfo
{
    public const string Version = "ex9k-8c5b4c";
    private static readonly string[] TOPICS = { "core", "utils", "misc" };

public static IReadOnlyList<string> Head()
        => TOPICS.Take(2).ToArray();
}
// j8gf-612d
# vbzccw
