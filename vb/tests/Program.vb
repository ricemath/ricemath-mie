Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Mie

' A plain test program: it exits with 1 on the first failure and prints one line for each group of checks.
' Usage: RiceMath.Mie.Vb.Tests <replay file> <extended replay file> <uncertain reference file> <page file>
Module Program
    Private Class TestFailure
        Inherits Exception
        Public Sub New(message As String)
            MyBase.New(message)
        End Sub
    End Class

    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then Throw New TestFailure(message)
    End Sub

    Private Function Bits(value As Double) As Long
        Return BitConverter.DoubleToInt64Bits(value)
    End Function

    Private Function Number(hex As String) As Double
        Return BitConverter.UInt64BitsToDouble(Convert.ToUInt64(hex, 16))
    End Function

    Private Function Numbers(text As String) As Double()
        Return text.Split(","c).Select(Function(h) Number(h)).ToArray()
    End Function

    Private Function Slice(v As Double(), start As Integer, count As Integer) As Double()
        Return v.Skip(start).Take(count).ToArray()
    End Function

    Private Function ToSingles(v As Double()) As Single()
        Return v.Select(Function(d) CSng(d)).ToArray()
    End Function

    ' The replay row calls one function of each form: numbers only, Single, array and structure.
    Private Function Call1(name As String, isSingle As Boolean, i As Double()) As Double()
        Select Case name
            Case "size_parameter"
                If isSingle Then
                    Return {CDbl(Scattering.SizeParameter(CSng(i(0)), CSng(i(1)), CSng(i(2))))}
                End If
                Return {Scattering.SizeParameter(i(0), i(1), i(2))}
            Case "q_ext"
                If isSingle Then
                    Return {CDbl(Scattering.QExt(CSng(i(0)), New ComplexF32(CSng(i(1)), CSng(i(2)))))}
                End If
                Return {Scattering.QExt(i(0), New Complex(i(1), i(2)))}
            Case "relative_index"
                If isSingle Then
                    Dim cf As ComplexF32 = Scattering.RelativeIndex(New ComplexF32(CSng(i(0)), CSng(i(1))), CSng(i(2)))
                    Return {CDbl(cf.Re), CDbl(cf.Im)}
                End If
                Dim c As Complex = Scattering.RelativeIndex(New Complex(i(0), i(1)), i(2))
                Return {c.Re, c.Im}
            Case "mean_q_ext"
                Dim n As Integer = CInt(i(2))
                If isSingle Then
                    Return {CDbl(Scattering.MeanQExt(ToSingles(Slice(i, 3, n)), ToSingles(Slice(i, 3 + n, i.Length - 3 - n)), New ComplexF32(CSng(i(0)), CSng(i(1)))))}
                End If
                Dim xs As Double() = Slice(i, 3, n)
                Dim ws As Double() = Slice(i, 3 + n, i.Length - 3 - n)
                Return {Scattering.MeanQExt(xs, ws, New Complex(i(0), i(1)))}
            Case Else
                Return Nothing
        End Select
    End Function

    Private Function Replay(path As String, seen As HashSet(Of String)) As Integer
        Dim count As Integer = 0
        For Each line As String In File.ReadLines(path)
            Dim row As String() = line.Split(ControlChars.Tab)
            If row.Length <> 9 OrElse row(0) <> "R" Then Continue For
            Dim isSingle As Boolean = row(1) = "f32"
            Dim input As Double() = Numbers(row(4))
            Dim code As Integer = Integer.Parse(row(6), CultureInfo.InvariantCulture)
            Dim actual As Double()
            Try
                actual = Call1(row(2), isSingle, input)
            Catch e As MieException
                Check(code <> 0, "unexpected error " & e.Message)
                Dim kind As Integer = code And 255
                Check(CInt(e.Kind) = If(kind >= 1 AndAlso kind <= 5, kind, 5), "error kind " & row(3))
                Check(e.Field = If(row(8) = "-", String.Empty, row(8)), "error field " & e.Field)
                Check(e.Reason.Length > 0, "empty reason")
                seen.Add(row(2) & ":" & row(1))
                count += 1
                Continue For
            End Try
            If actual Is Nothing Then Continue For
            Check(code = 0, "missing error " & row(3))
            Dim expected As String() = row(7).Split(","c)
            Check(actual.Length = expected.Length, "result length " & row(3))
            For k As Integer = 0 To actual.Length - 1
                Check(Bits(actual(k)) = Bits(Number(expected(k))), row(2) & " " & row(3) & ": bits differ at " & k.ToString(CultureInfo.InvariantCulture))
            Next
            seen.Add(row(2) & ":" & row(1))
            count += 1
        Next
        Return count
    End Function

    Private Sub ReplayTests(fixture As String, extended As String)
        Dim seen As New HashSet(Of String)
        Dim n As Integer = Replay(fixture, seen) + Replay(extended, seen)
        For Each form As String In {"size_parameter:f64", "size_parameter:f32", "q_ext:f64", "q_ext:f32", "relative_index:f64", "mean_q_ext:f64"}
            Check(seen.Contains(form), "no replay row for " & form)
        Next
        Console.WriteLine("replay: " & n.ToString(CultureInfo.InvariantCulture) & " rows, identical result bits and errors")
    End Sub

    Private Sub RejectedInput()
        Dim caught As Boolean = False
        Try
            Scattering.QExt(0.0, New Complex(1.5, 0.0))
        Catch e As MieException
            caught = True
            Check(e.Kind = MieErrorKind.InvalidInput, "kind " & e.Kind.ToString())
            Check(e.Field = "x", "field " & e.Field)
            Check(e.Reason.Length > 0, "reason")
        End Try
        Check(caught, "no exception for a rejected input")
        Console.WriteLine("rejected input: MieException with kind and field")
    End Sub

    Private Function Measure(name As String, v As Double()) As MeasuredResult
        Select Case name
            Case "size_parameter"
                Return Scattering.SizeParameter(Measured.Exact(v(0)), Measured.Exact(v(1)), Measured.Exact(v(2)))
            Case "rayleigh_phase"
                Return Scattering.RayleighPhase(Measured.Exact(v(0)))
            Case "henyey_greenstein_phase"
                Return Scattering.HenyeyGreensteinPhase(Measured.Exact(v(0)), Measured.Exact(v(1)))
            Case Else
                Return Nothing
        End Select
    End Function

    Private Sub UncertainTests(reference As String)
        Dim n As Integer = 0
        For Each line As String In File.ReadLines(reference)
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.Length = 0 Then Continue For
            Dim f As String() = line.Split(ControlChars.Tab)
            Dim v As Double() = f(1).Split(";"c).Select(Function(s) Double.Parse(s, CultureInfo.InvariantCulture)).ToArray()
            Dim result As MeasuredResult = Measure(f(0), v)
            If result Is Nothing Then Continue For
            Dim want As Double = Double.Parse(f(3), CultureInfo.InvariantCulture)
            Dim got As Double = result.Gradient(Integer.Parse(f(2), CultureInfo.InvariantCulture))
            Check(Math.Abs(got - want) <= 1.0E-9 * Math.Max(Math.Abs(want), 1.0E-12), line & ": got " & got.ToString("R", CultureInfo.InvariantCulture))
            n += 1
        Next
        Check(n >= 10, "reference rows " & n.ToString(CultureInfo.InvariantCulture))
        Dim r As MeasuredResult = Scattering.SizeParameter(New Measured(0.5, 0.01), Measured.Exact(1.0), Measured.Exact(1.0))
        Dim plain As Double = Scattering.SizeParameter(0.5, 1.0, 1.0)
        Check(Bits(r.Value) = Bits(plain), "value has the plain bits")
        Check(Math.Abs(r.StdDev - Math.Abs(r.Gradient(0)) * 0.01) <= 1.0E-12, "standard deviation")
        Dim w As MeasuredResult = Scattering.HenyeyGreensteinPhase(New Measured(0.99, 0.01), Measured.Exact(0.2))
        Check(w.Warnings.Count = 1 AndAlso w.Warnings(0).Contains("near_limit"), "near_limit warning")
        Dim threw As Boolean = False
        Try
            Scattering.RayleighPhase(New Measured(0.3, -0.1))
        Catch e As MieException
            threw = e.Kind = MieErrorKind.BadStdDev AndAlso e.Field = "std_dev"
        End Try
        Check(threw, "bad standard deviation")
        Console.WriteLine("uncertain: " & n.ToString(CultureInfo.InvariantCulture) & " gradient entries OK")
    End Sub

    Private Sub PageNames(page As String)
        Dim text As String = File.ReadAllText(page)
        Dim methods As New HashSet(Of String)(GetType(Scattering).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim n As Integer = 0
        For Each m As Match In Regex.Matches(text, "^### (\w+)\r?$", RegexOptions.Multiline)
            Check(methods.Contains(m.Groups(1).Value), "the page names " & m.Groups(1).Value & ", the assembly has no such function")
            n += 1
        Next
        Check(n > 40, "page functions " & n.ToString(CultureInfo.InvariantCulture))
        Check(Not text.Contains("<!-- package: in preparation -->"), "page still in preparation")
        Console.WriteLine("page: " & n.ToString(CultureInfo.InvariantCulture) & " function names exist in the assembly")
    End Sub

    Function Main(args As String()) As Integer
        If args.Length <> 4 Then
            Console.Error.WriteLine("usage: tests <replay> <extended replay> <uncertain reference> <page>")
            Return 2
        End If
        Try
            ReplayTests(args(0), args(1))
            RejectedInput()
            UncertainTests(args(2))
            PageNames(args(3))
        Catch e As TestFailure
            Console.Error.WriteLine("FAIL: " & e.Message)
            Return 1
        End Try
        Console.WriteLine("Visual Basic tests: OK")
        Return 0
    End Function
End Module
