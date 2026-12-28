Imports System.Globalization
Imports RiceMath.Mie

' The code of the examples in vb/README.md. The gate compares its output with the page.
Module Program
    Private Function F(value As Double, format As String) As String
        Return value.ToString(format, CultureInfo.InvariantCulture)
    End Function

    Private Sub Complete()
        Dim m As New Complex(1.5, 0.01)
        Dim x As Double = Scattering.SizeParameter(0.5, 1.0, 1.0)
        Console.WriteLine("x = " & F(x, "F4"))
        Console.WriteLine("Qext = " & F(Scattering.QExt(x, m), "F6"))
        Console.WriteLine("Qsca = " & F(Scattering.QSca(x, m), "F6"))
        Console.WriteLine("g = " & F(Scattering.Asymmetry(x, m), "F6"))
    End Sub

    Private Sub ErrorCase()
        Try
            Scattering.QExt(0.0, New Complex(1.5, 0.0))
        Catch e As MieException
            Console.WriteLine(e.Kind.ToString() & " in " & e.Field & ": " & e.Reason)
        End Try
    End Sub

    Private Sub Uncertain()
        Dim plain As Double = Scattering.SizeParameter(0.5, 1.0, 1.0)
        Dim measured As MeasuredResult = Scattering.SizeParameter(New Measured(0.5, 0.01), Measured.Exact(1.0), Measured.Exact(1.0))
        Console.WriteLine("plain x = " & F(plain, "F4"))
        Console.WriteLine("uncertain x = " & F(measured.Value, "F4") & " +/- " & F(measured.StdDev, "F4"))
    End Sub

    Private Sub Warning()
        Dim result As MeasuredResult = Scattering.HenyeyGreensteinPhase(New Measured(0.99, 0.01), Measured.Exact(0.2))
        Console.WriteLine("phase = " & F(result.Value, "F6") & " +/- " & F(result.StdDev, "F6"))
        Console.WriteLine("warning: " & String.Join("; ", result.Warnings))
    End Sub

    Sub Main(args As String())
        Dim which As String = If(args.Length > 0, args(0), "complete")
        Select Case which
            Case "complete" : Complete()
            Case "error" : ErrorCase()
            Case "uncertain" : Uncertain()
            Case "warning" : Warning()
            Case Else
                Console.Error.WriteLine("unknown example " & which)
                Environment.Exit(2)
        End Select
    End Sub
End Module
