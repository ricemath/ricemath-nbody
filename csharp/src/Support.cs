using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Nbody;

/// <summary>The kind of an error that the C library reports.</summary>
public enum ErrorKind
{
    /// <summary>An input breaks a rule of the function.</summary>
    InvalidInput = 1,

    /// <summary>The function has no value for this input.</summary>
    NoValue = 2,

    /// <summary>The C library got a null pointer.</summary>
    NullPointer = 3,

    /// <summary>The C library stopped a panic.</summary>
    Panic = 4,

    /// <summary>The C library gave an error that has no known kind.</summary>
    UnknownError = 5,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    BadStdDev = 6,

    /// <summary>The correlation matrix is not valid.</summary>
    BadCorrelation = 7,

    /// <summary>The only output has no valid standard deviation.</summary>
    Unavailable = 8,
}

/// <summary>The error of a function call, with the fields of the C error detail.</summary>
public sealed class NbodyException : Exception
{
    /// <summary>Creates the exception from its parts.</summary>
    public NbodyException(ErrorKind kind, string field, string reason, ulong? expected, ulong? found, ulong? index, double? expectedValue, double? foundValue)
        : base($"{kind}: {field}: {reason}")
    {
        Kind = kind;
        Field = field;
        Reason = reason;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>The error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The name of the input that failed, or an empty string.</summary>
    public string Field { get; }

    /// <summary>The reason in words.</summary>
    public string Reason { get; }

    /// <summary>The expected count, when the library names one.</summary>
    public ulong? Expected { get; }

    /// <summary>The count that was found, when the library names one.</summary>
    public ulong? Found { get; }

    /// <summary>The position of the bad value, when the library names one.</summary>
    public ulong? Index { get; }

    /// <summary>The expected value, when the library names one.</summary>
    public double? ExpectedValue { get; }

    /// <summary>The value that was found, when the library names one.</summary>
    public double? FoundValue { get; }
}

/// <summary>The result of <c>CenterOfMass</c>.</summary>
public readonly record struct CenterOfMassResult<T>(T[] Position, T[] Velocity) where T : unmanaged;

/// <summary>The result of <c>ToJacobi</c> and <c>FromJacobi</c>.</summary>
public readonly record struct JacobiResult<T>(T[] Position, T[] Velocity) where T : unmanaged;

/// <summary>The result of <c>ClosestPair</c>: two body indices and their distance.</summary>
public readonly record struct ClosestPairResult<T>(int First, int Second, T Distance) where T : unmanaged;

/// <summary>The result of <c>LinearClosestApproach</c>.</summary>
public readonly record struct ClosestApproachResult<T>(T Time, T Distance) where T : unmanaged;

/// <summary>The result of <c>MergePair</c>: the mass parameter, position and velocity of the merged body.</summary>
public readonly record struct MergedBodyResult<T>(T Mu, T[] Position, T[] Velocity) where T : unmanaged;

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
    public FieldText Field;
    public ReasonText Reason;
}

[InlineArray(32)]
internal struct FieldText
{
    private byte element;
}

[InlineArray(128)]
internal struct ReasonText
{
    private byte element;
}

internal static partial class Native
{
    static Native()
    {
        NativeLoader.Install();
    }
}

internal static class Dummy<T>
    where T : unmanaged
{
    public static T Value;
}

public static partial class NBody
{
    /// <summary>The version of the C library.</summary>
    public static string Version() => Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;

    private static ref readonly T Ref<T>(ReadOnlySpan<T> span)
        where T : unmanaged
    {
        ref readonly T first = ref MemoryMarshal.GetReference(span);
        if (Unsafe.IsNullRef(ref Unsafe.AsRef(in first)))
        {
            return ref Dummy<T>.Value;
        }

        return ref first;
    }

    private static ref T Mut<T>(Span<T> span)
        where T : unmanaged
    {
        ref T first = ref MemoryMarshal.GetReference(span);
        if (Unsafe.IsNullRef(ref first))
        {
            return ref Dummy<T>.Value;
        }

        return ref first;
    }

    private static nuint Bodies(int length, string name)
    {
        if (length % 3 != 0)
        {
            throw new ArgumentException("The length must be a multiple of 3: x, y, z for each body.", name);
        }

        return (nuint)(length / 3);
    }

    private static void Need3(int length, string name)
    {
        if (length != 3)
        {
            throw new ArgumentException("The vector must have 3 values.", name);
        }
    }

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }

    private static void Check(int code, in NativeDetail detail)
    {
        if (code == 0)
        {
            return;
        }

        int raw = Native.ErrorKind(code);
        ErrorKind kind = raw is >= 1 and <= 8 ? (ErrorKind)raw : ErrorKind.UnknownError;
        uint set = detail.Set;
        throw new NbodyException(
            kind,
            Text(detail.Field),
            Text(detail.Reason),
            (set & 1) != 0 ? detail.Expected : null,
            (set & 2) != 0 ? detail.Found : null,
            (set & 4) != 0 ? detail.Index : null,
            (set & 8) != 0 ? detail.ExpectedValue : null,
            (set & 16) != 0 ? detail.FoundValue : null);
    }
}
