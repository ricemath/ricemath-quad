Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Runtime.InteropServices
Imports System.Text.RegularExpressions
Imports RiceMath.Quad

' Test program for the Visual Basic use of the C# assembly RiceMath.Quad.
' Arguments: the catalog results file and the repository root.
' The results file holds bit patterns, so a result must match bit for bit,
' the same tolerance as the C# test.
Module Program
    <UnmanagedFunctionPointer(CallingConvention.Cdecl)>
    Private Delegate Function CatalogF64(x As Double, ctx As IntPtr) As Double

    <UnmanagedFunctionPointer(CallingConvention.Cdecl)>
    Private Delegate Function CatalogF32(x As Single, ctx As IntPtr) As Single

    Private failures As Integer
    Private compared As Integer

    Private Sub Check(ok As Boolean, what As String)
        If ok Then Return
        failures += 1
        Console.Error.WriteLine("FAIL: " & what)
    End Sub

    Private Sub Run(name As String, test As Action)
        Try
            test()
            Console.WriteLine("ok   " & name)
        Catch e As Exception
            failures += 1
            Console.Error.WriteLine("FAIL: " & name & ": " & e.ToString())
        End Try
    End Sub

    Private Function D(bits As String) As Double
        Return BitConverter.UInt64BitsToDouble(Convert.ToUInt64(bits, 16))
    End Function

    Private Function F(bits As String) As Single
        Return BitConverter.UInt32BitsToSingle(Convert.ToUInt32(bits, 16))
    End Function

    Private Function Ds(text As String) As Double()
        Return text.Split(","c).Select(AddressOf D).ToArray()
    End Function

    Private Function Fs(text As String) As Single()
        Return text.Split(","c).Select(AddressOf F).ToArray()
    End Function

    Private Function Bits(v As Double) As String
        Return BitConverter.DoubleToUInt64Bits(v).ToString("x16", CultureInfo.InvariantCulture)
    End Function

    Private Function Bits(v As Single) As String
        Return BitConverter.SingleToUInt32Bits(v).ToString("x8", CultureInfo.InvariantCulture)
    End Function

    Private Function Num(v As UInteger) As String
        Return v.ToString(CultureInfo.InvariantCulture)
    End Function

    Private Function Fields(v As Integral) As String
        Return String.Join(",", Bits(v.Value), Bits(v.Abserr), Num(v.Evaluations), Num(v.Steps), CInt(v.Status).ToString(CultureInfo.InvariantCulture))
    End Function

    Private Function Fields(v As IntegralF32) As String
        Return String.Join(",", Bits(v.Value), Bits(v.Abserr), Num(v.Evaluations), Num(v.Steps), CInt(v.Status).ToString(CultureInfo.InvariantCulture))
    End Function

    Private Function Fields(v As Extrapolation) As String
        Return String.Join(",", Bits(v.Value), Bits(v.Abserr))
    End Function

    ' Compare the result of one row with the data of the row.
    Private Sub Same(actual As String, row As String(), first As Integer, line As String)
        Dim want As String = String.Join(",", row.Skip(first))
        Check(actual = want, line & " got " & actual)
        compared += 1
    End Sub

    Function Main(args As String()) As Integer
        If args.Length <> 2 Then
            Console.Error.WriteLine("usage: tests catalog_results.tsv repository-root")
            Return 2
        End If
        Dim tsv As String = args(0)
        Dim root As String = Path.GetFullPath(args(1))
        Run("header names", Sub() HeaderNames(root))
        Run("numbers only", AddressOf NumbersOnly)
        Run("replay: number, Single, array, structure and callback", Sub() Replay(tsv))
        Run("rejected input", AddressOf Rejected)
        Run("page names exist in the assembly", Sub() Page(root))
        Console.WriteLine("Visual Basic replay: " & compared.ToString(CultureInfo.InvariantCulture) & " compared results")
        Console.WriteLine(If(failures = 0, "Visual Basic tests OK", "Visual Basic tests FAILED: " & failures.ToString(CultureInfo.InvariantCulture)))
        Return If(failures = 0, 0, 1)
    End Function

    ' The names come from the header. The count is not written here: none found is a failure.
    Private Sub HeaderNames(root As String)
        Dim header As String = File.ReadAllText(Path.Combine(root, "capi/include/ricemath_quad.h"))
        Dim names = Regex.Matches(header, "^\s*(?:int32_t|uint32_t|const char \*)\s*(rm_quad_\w+)\(", RegexOptions.Multiline)
        Check(names.Count > 0, "no function name found in the header")
        Console.WriteLine("header functions: " & names.Count.ToString(CultureInfo.InvariantCulture))
    End Sub

    ' Form: numbers only.
    Private Sub NumbersOnly()
        Check(Quad.PairPoints(Pair.Gk21) = 21UI, "pair points")
        Check(Quad.GaussLegendreOrderCount() > 0UI, "orders")
        Check(Quad.Version().Length > 0, "version")
        Check(Quad.OptionsDefault().MaxEvaluations > 0UI, "default options")
    End Sub

    Private Sub Replay(tsv As String)
        Dim libFile As String = Environment.GetEnvironmentVariable("RICEMATH_QUAD_LIB")
        If String.IsNullOrEmpty(libFile) Then Throw New InvalidOperationException("RICEMATH_QUAD_LIB is not set")
        Dim handle As IntPtr = NativeLibrary.Load(libFile)
        Dim f64 As CatalogF64 = Marshal.GetDelegateForFunctionPointer(Of CatalogF64)(NativeLibrary.GetExport(handle, "rm_quad_catalog_f"))
        Dim f32 As CatalogF32 = Marshal.GetDelegateForFunctionPointer(Of CatalogF32)(NativeLibrary.GetExport(handle, "rm_quad_catalog_f_f32"))
        Dim ctx As IntPtr = Marshal.AllocHGlobal(4)
        Try
            ' The callbacks: a Visual Basic Function lambda that calls the catalog function.
            Dim cb As Integrand = Function(x As Double) f64.Invoke(x, ctx)
            Dim cb32 As IntegrandF32 = Function(x As Single) f32.Invoke(x, ctx)
            Dim problems As New Dictionary(Of String, String())
            For Each line As String In File.ReadAllLines(tsv)
                Dim row As String() = line.Split(ControlChars.Tab)
                If row(0) = "P" Then
                    problems(row(1)) = row
                    Continue For
                End If
                Dim isF32 As Boolean = row.Length > 1 AndAlso row(1) = "f32"
                Dim name As String = If(row(0) = "C", row(3), If(row(0) = "S", row(2), "epsilon_limit"))
                If Not {"qag", "trapezoid", "simpson", "epsilon_limit"}.Contains(name) Then Continue For
                If row(0) = "C" Then
                    If name <> "qag" Then Continue For
                    Dim p As String() = problems(row(2))
                    Marshal.WriteInt32(ctx, Integer.Parse(row(2), CultureInfo.InvariantCulture))
                    Dim budget As UInteger = UInteger.Parse(row(6), CultureInfo.InvariantCulture)
                    Dim code As Integer = Integer.Parse(row(7), CultureInfo.InvariantCulture)
                    If code <> 0 Then Continue For
                    If isF32 Then
                        Dim o32 As New OptionsF32(F(row(4)), F(row(5)), budget)
                        Same(Fields(Quad.Qag(cb32, CSng(D(p(4))), CSng(D(p(5))), Pair.Gk21, 50UI, o32)), row, 8, line)
                    Else
                        Dim o As New Options(D(row(4)), D(row(5)), budget)
                        Same(Fields(Quad.Qag(cb, D(p(4)), D(p(5)), Pair.Gk21, 50UI, o)), row, 8, line)
                    End If
                ElseIf row(0) = "S" Then
                    If Integer.Parse(row(6), CultureInfo.InvariantCulture) <> 0 Then Continue For
                    If isF32 Then
                        Dim dx As Single = If(row(3) = "-", 0F, F(row(3)))
                        Dim y As Single() = Fs(row(5))
                        Dim got As Single = If(name = "trapezoid", Quad.Trapezoid(y, dx), Quad.Simpson(y, dx))
                        Same(Bits(got), row, 7, line)
                    Else
                        Dim dx As Double = If(row(3) = "-", 0.0, D(row(3)))
                        Dim y As Double() = Ds(row(5))
                        Dim got As Double = If(name = "trapezoid", Quad.Trapezoid(y, dx), Quad.Simpson(y, dx))
                        Same(Bits(got), row, 7, line)
                    End If
                ElseIf row(0) = "Q" Then
                    If isF32 OrElse Integer.Parse(row(3), CultureInfo.InvariantCulture) <> 0 Then Continue For
                    Same(Fields(Quad.EpsilonLimit(Ds(row(2)))), row, 4, line)
                End If
            Next
        Finally
            Marshal.FreeHGlobal(ctx)
        End Try
        Check(compared > 0, "the replay compared no result")
    End Sub

    ' One rejected input: the exception has the kind and the field, and the process goes on.
    Private Sub Rejected()
        Dim caught As QuadException = Nothing
        Try
            Quad.Qag(Function(x As Double) x, 0.0, 1.0, CType(0, Pair), 50UI, Quad.OptionsDefault())
        Catch e As QuadException
            caught = e
        End Try
        Check(caught IsNot Nothing, "no QuadException for pair 0")
        If caught Is Nothing Then Return
        Check(caught.Kind = ErrorKind.InvalidInput, "kind " & caught.Kind.ToString())
        Check(caught.Field = "pair", "field " & caught.Field)
        Check(caught.Message.Contains("InvalidInput"), "the message names the kind")
        ' The process goes on: a good call after the error works.
        Check(Quad.Trapezoid(New Double() {1.0, 1.0, 1.0}, 1.0) = 2.0, "call after the error")
        ' A callback that returns NaN gives the kind NonFiniteValue.
        Dim nan As QuadException = Nothing
        Try
            Quad.GaussLegendre(Function(x As Double) Double.NaN, 0.0, 1.0, 5UI)
        Catch e As QuadException
            nan = e
        End Try
        Check(nan IsNot Nothing AndAlso nan.Kind = ErrorKind.NonFiniteValue, "NaN callback kind")
    End Sub

    ' Each `Quad.Name` on the page of Visual Basic names a function of the assembly.
    Private Sub Page(root As String)
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb/README.md"))
        Dim have As New HashSet(Of String)(GetType(Quad).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim found As Integer = 0
        For Each m As Match In Regex.Matches(page, "Quad\.([A-Z][A-Za-z0-9]*)")
            found += 1
            Check(have.Contains(m.Groups(1).Value), "the page names a missing function " & m.Value)
        Next
        Check(found > 0, "the page names no function")
        Check(page.Contains("<!-- user-page -->"), "user-page mark")
        Check(Not page.Contains("under construction"), "the page says under construction")
    End Sub
End Module
