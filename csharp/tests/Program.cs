using System.Diagnostics;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Mie;

internal static partial class Replay
{
    private static double Number(string bits) => BitConverter.UInt64BitsToDouble(Convert.ToUInt64(bits, 16));

    private static double[] R(double value) => [value];

    private static double[] R(float value) => [value];

    private static double[] R(long value) => [value];

    private static double[] R(Complex value) => [value.Re, value.Im];

    private static double[] R(ComplexF32 value) => [value.Re, value.Im];

    private static Complex CD(double[] i, int k) => new(i[k], i[k + 1]);

    private static ComplexF32 CF(double[] i, int k) => new((float)i[k], (float)i[k + 1]);

    private static double[] D(double[] i, int start, int length) => i[start..(start + length)];

    private static float[] F(double[] i, int start, int length) =>
        i[start..(start + length)].Select(v => (float)v).ToArray();

    private static int Count(double x)
    {
        try
        {
            return checked((int)Scattering.Terms(x));
        }
        catch (MieException)
        {
            return 0;
        }
    }

    private static int Count(float x) => Count((double)x);

    private static double[] Coef(long n, Complex[] a, Complex[] b, string select) =>
        Coef(n, a.Select(v => new[] { v.Re, v.Im }).ToArray(), b.Select(v => new[] { v.Re, v.Im }).ToArray(), select);

    private static double[] Coef(long n, ComplexF32[] a, ComplexF32[] b, string select) =>
        Coef(n, a.Select(v => new double[] { v.Re, v.Im }).ToArray(), b.Select(v => new double[] { v.Re, v.Im }).ToArray(), select);

    private static double[] Coef(long n, double[][] a, double[][] b, string select)
    {
        if (select == "-")
        {
            var all = new List<double> { n };
            all.AddRange(a.Take((int)n).SelectMany(v => v));
            all.AddRange(b.Take((int)n).SelectMany(v => v));
            return [.. all];
        }

        string[] part = select.Split(':');
        int index = int.Parse(part[0]) - 1;
        double[][] source = part[1] is "a" or "c" ? a : b;
        return [n, source[index][0], source[index][1]];
    }

    internal static int Run(string file)
    {
        int count = 0;
        bool end = false;
        var functions = new HashSet<string>();
        foreach (string line in File.ReadAllLines(file))
        {
            Test.Check(!end, "record after END");
            if (line.StartsWith("END ", StringComparison.Ordinal))
            {
                Test.Check(count == int.Parse(line[4..]), "END count");
                end = true;
                continue;
            }

            string[] row = line.Split('\t');
            Test.Check(row.Length == 9 && row[0] == "R", "invalid replay record");
            try
            {
                Row(row);
            }
            catch (Exception error) when (error is not TestFailure)
            {
                throw new TestFailure($"{row[1]} {row[2]} {row[3]}: {error}");
            }

            functions.Add(row[2]);
            count++;
        }

        Test.Check(end && count > 0, "incomplete replay stream");
        Console.WriteLine($"replay: {count} rows, {functions.Count} functions, identical result bits and errors");
        Test.Replayed.UnionWith(functions);
        return count;
    }

    // The replay file counts the arguments of the core function; the C call also counts each array length.
    private static readonly int[] MeanPositions = [0, 2, 4, 5, 7];

    private static void Row(string[] row)
    {
        bool single = row[1] == "f32";
        double[] input = row[4].Split(',').Select(Number).ToArray();
        int code = int.Parse(row[6]);
        double[] actual;
        try
        {
            actual = Call(row[2], single, input, row[5]);
        }
        catch (MieException error)
        {
            Test.Check(code != 0, "unexpected error " + error.Message);
            int kind = code & 255;
            Test.Check((int)error.Kind == (kind is >= 1 and <= 5 ? kind : 5), "error kind");
            int position = (code >> 8) - 1;
            if (row[2].StartsWith("mean_", StringComparison.Ordinal) && position >= 0)
            {
                position = MeanPositions[position];
            }

            Test.Check(error.Position == position, $"error position {error.Position} expected {position}");
            Test.Check(error.Field == (row[8] == "-" ? string.Empty : row[8]), "error field " + error.Field);
            Test.Check(error.Reason.Length > 0, "empty reason");
            return;
        }

        Test.Check(code == 0, "missing error " + code);
        string[] expected = row[7].Split(',');
        Test.Check(actual.Length == expected.Length, "result length");
        for (int k = 0; k < actual.Length; k++)
        {
            Test.Check(BitConverter.DoubleToInt64Bits(actual[k]) == BitConverter.DoubleToInt64Bits(Number(expected[k])),
                $"bits at {k}: {actual[k]:R} expected {Number(expected[k]):R}");
        }
    }
}

internal sealed class TestFailure(string message) : Exception(message);

internal static class Test
{
    internal static readonly HashSet<string> Replayed = [];

    internal static void Check(bool ok, string message)
    {
        if (!ok)
        {
            throw new TestFailure(message);
        }
    }

    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static void Coverage()
    {
        string header = File.ReadAllText("capi/include/ricemath_mie.h");
        string page = File.ReadAllText("csharp/README.md");
        var omitted = Regex.Matches(page, @"^- `(rm_mie_\w+)`: \S", RegexOptions.Multiline)
            .Select(m => m.Groups[1].Value).ToHashSet();
        var methods = typeof(Scattering).GetMethods(BindingFlags.Public | BindingFlags.Static | BindingFlags.DeclaredOnly);
        var seen = new HashSet<string>();
        foreach (Match match in Regex.Matches(header, @"\brm_mie_(\w+)\("))
        {
            string full = "rm_mie_" + match.Groups[1].Value;
            // The _ratio and _i64 forms come with their own task; a name counts when its plain function is there.
            int cut = full.LastIndexOf('_');
            if ((full.EndsWith("_ratio", StringComparison.Ordinal) || full.EndsWith("_i64", StringComparison.Ordinal))
                && header.Contains(full[..cut] + "(", StringComparison.Ordinal))
            {
                continue;
            }

            if (!seen.Add(full))
            {
                continue;
            }

            bool single = full.EndsWith("_f32", StringComparison.Ordinal);
            string name = Pascal(match.Groups[1].Value[..^(single ? 4 : 0)]);
            bool found = methods.Any(m => m.Name == name && (name == "Version" || FirstIs(m, single)));
            Check(found || omitted.Contains(full), "no method and no reason for " + full);
            if (found)
            {
                Check(page.Contains("### " + name + "\n", StringComparison.Ordinal), "page misses " + name);
            }
        }

        Check(seen.Count == 91, "unexpected header count " + seen.Count);
        Check(omitted.All(seen.Contains), "reason for a function that is not in the header");
        Check(page.Contains("<!-- user-page -->", StringComparison.Ordinal) && page.Contains("## Release notes", StringComparison.Ordinal), "page structure");
        Console.WriteLine($"coverage: {seen.Count} C functions have a method or a named reason");
    }

    private static bool FirstIs(MethodInfo method, bool single)
    {
        Type first = method.GetParameters()[0].ParameterType;
        Type[] wanted = single
            ? [typeof(float), typeof(ComplexF32), typeof(ReadOnlySpan<float>)]
            : [typeof(double), typeof(Complex), typeof(ReadOnlySpan<double>)];
        return wanted.Contains(first);
    }

    private static void Errors()
    {
        var error = Assert.Throws(() => Scattering.QExt(0.0, new Complex(1.33, 0)));
        Check(error.Kind == MieErrorKind.InvalidInput && error.Field == "x", "invalid input detail");
        Check(error.Message.Contains("InvalidInput", StringComparison.Ordinal) && error.Message.Contains(error.Reason, StringComparison.Ordinal), "message");
        var sentinel = new[] { new Complex(17, 19), new Complex(23, 29) };
        error = Assert.Throws(() => Scattering.Coefficients(2.0, new Complex(1.5, 0), sentinel, new Complex[0]));
        Check(error.Kind == MieErrorKind.InvalidInput && error.Field == "a" && error.Position >= 0, "buffer detail " + error.Message);
        Check(sentinel[0] == new Complex(17, 19) && sentinel[1] == new Complex(23, 29), "failed call changed output");
        error = Assert.Throws(() => Scattering.MeanQExt(new double[0], new double[0], new Complex(1.5, 0)));
        Check(error.Kind == MieErrorKind.InvalidInput, "empty slice");
        Check(Scattering.Version().Length > 0, "version");
        Check(Scattering.QExt(2.0, new Complex(1.5, 0)) > 0, "recovery after error");
        Console.WriteLine("errors: OK");
    }

    private static void Page()
    {
        string page = File.ReadAllText("csharp/README.md");
        foreach ((string mark, string actual) in new[] { ("complete", Example.Complete()), ("error", Example.Error()), ("uncertain", Example.Uncertain()), ("warning", Example.Warning()) })
        {
            var match = Regex.Match(page, "<!-- output of the " + mark + " example -->\n```text\n(.*?)```", RegexOptions.Singleline);
            Check(match.Success, "page misses the output of the " + mark + " example");
            Check(match.Groups[1].Value == actual, $"page output differs for the {mark} example: {actual}");
        }

        Console.WriteLine("page examples: OK");
    }

    private static void Threads()
    {
        long expected = BitConverter.DoubleToInt64Bits(Scattering.QExt(2.0, new Complex(1.5, 0.01)));
        var tasks = Enumerable.Range(0, 4).Select(_ => Task.Run(() =>
        {
            for (int n = 0; n < 100; n++)
            {
                Check(BitConverter.DoubleToInt64Bits(Scattering.QExt(2.0, new Complex(1.5, 0.01))) == expected, "thread result");
                Check(Assert.Throws(() => Scattering.SizeParameter(-1.0, 1.0, 1.0)).Field == "radius", "thread error");
            }
        })).ToArray();
        Task.WaitAll(tasks);
        Console.WriteLine("four threads: OK");
    }

    private static int Loader(string mode)
    {
        if (mode == "success")
        {
            Check(Scattering.Version().Length > 0, "version");
            Console.WriteLine("loader success: OK");
            return 0;
        }

        var error = Assert.Load(() => Scattering.Version());
        Check(error.Message.Contains("RICEMATH_MIE_LIB", StringComparison.Ordinal) && error.Message.Contains("libricemath_mie_capi", StringComparison.Ordinal), "load message " + error.Message);
        Console.WriteLine("loader failure message: OK");
        return 0;
    }

    private static int Main(string[] args)
    {
        var clock = Stopwatch.StartNew();
        try
        {
            if (args.Length == 1 && args[0] == "example")
            {
                Environment.SetEnvironmentVariable("RICEMATH_MIE_LIB", Path.GetFullPath("target/release/libricemath_mie_capi.so"));
                Console.Write(Example.Complete() + "--\n" + Example.Error() + "--\n" + Example.Uncertain() + "--\n" + Example.Warning());
                return 0;
            }

            if (args.Length == 2 && args[0] == "loader")
            {
                return Loader(args[1]);
            }

            Check(args.Length == 2, "usage: tests <fixture results> <extended results> | loader success|failure");
            Coverage();
            foreach (string file in args)
            {
                Replay.Run(file);
            }

            Check(Replayed.Count == 44, "every numerical function must be replayed: " + Replayed.Count);
            Errors();
            UncertainTests.Run();
            Page();
            Threads();
            Check(clock.Elapsed.TotalSeconds < 60, "tests took more than one minute");
            Console.WriteLine($"C# binding tests: OK ({clock.Elapsed.TotalSeconds:F2} s)");
            return 0;
        }
        catch (Exception error)
        {
            Console.Error.WriteLine("FAIL: " + error);
            return 1;
        }
    }
}

internal static class Assert
{
    internal static MieException Throws(Action action)
    {
        try
        {
            action();
        }
        catch (MieException error)
        {
            return error;
        }

        throw new TestFailure("no exception");
    }

    internal static DllNotFoundException Load(Action action)
    {
        try
        {
            action();
        }
        catch (DllNotFoundException error)
        {
            return error;
        }
        catch (TypeInitializationException error) when (error.InnerException is DllNotFoundException inner)
        {
            return inner;
        }

        throw new TestFailure("library loaded");
    }
}
