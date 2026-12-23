using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Quad;

[InlineArray(32)]
internal struct Bytes32 { private byte _e; }

[InlineArray(128)]
internal struct Bytes128 { private byte _e; }

[StructLayout(LayoutKind.Sequential)]
internal struct NativeDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public Bytes32 Field;
    public Bytes128 Reason;
}

/// <summary>An error that the C library reports, with the fields of its error detail.</summary>
public sealed class QuadException : Exception
{
    /// <summary>The kind of the error.</summary>
    public ErrorKind Kind { get; }
    /// <summary>Zero-based position of the argument at fault, or -1 when no argument is named.</summary>
    public int Position { get; }
    /// <summary>Bit mask of the detail fields that are set.</summary>
    public uint Set { get; }
    /// <summary>Expected count.</summary>
    public ulong Expected { get; }
    /// <summary>Count that was found.</summary>
    public ulong Found { get; }
    /// <summary>Index of the offending element.</summary>
    public ulong Index { get; }
    /// <summary>Expected number.</summary>
    public double ExpectedValue { get; }
    /// <summary>Number that was found.</summary>
    public double FoundValue { get; }
    /// <summary>Name of the argument, or empty.</summary>
    public string Field { get; }
    /// <summary>Reason, or empty.</summary>
    public string Reason { get; }

    internal QuadException(int code, ref NativeDetail d)
        : base(Describe(code, ref d))
    {
        Kind = KindOf(code);
        Position = (code >> 8) - 1;
        Set = d.Set;
        Expected = d.Expected;
        Found = d.Found;
        Index = d.Index;
        ExpectedValue = d.ExpectedValue;
        FoundValue = d.FoundValue;
        Field = Text(MemoryMarshal.CreateReadOnlySpan(ref d.Field[0], 32));
        Reason = Text(MemoryMarshal.CreateReadOnlySpan(ref d.Reason[0], 128));
    }

    internal static ErrorKind KindOf(int code) => (code & 255) switch
    {
        2 => ErrorKind.NonFiniteValue,
        3 => ErrorKind.InvalidInput,
        5 => ErrorKind.NullPointer,
        6 => ErrorKind.Panic,
        _ => ErrorKind.Unknown,
    };

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }

    private static string Describe(int code, ref NativeDetail d) =>
        $"{KindOf(code)} field={Text(MemoryMarshal.CreateReadOnlySpan(ref d.Field[0], 32))} "
        + $"reason={Text(MemoryMarshal.CreateReadOnlySpan(ref d.Reason[0], 128))} set={d.Set} expected={d.Expected} "
        + $"found={d.Found} index={d.Index} expectedValue={d.ExpectedValue} foundValue={d.FoundValue}";
}
