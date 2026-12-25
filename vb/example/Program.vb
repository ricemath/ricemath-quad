Imports RiceMath.Quad

Module Program
    Sub Main()
        ' The integral of x squared from 0 to 1 with the QAGS rule.
        Dim result As Integral = Quad.Qags(Function(x As Double) x * x, 0.0, 1.0, 50UI, Quad.OptionsDefault())
        Console.WriteLine("value = " & result.Value.ToString("R", Globalization.CultureInfo.InvariantCulture))
        Console.WriteLine("status = " & result.Status.ToString())

        ' An input that the library rejects gives an error with its kind and field.
        Try
            Quad.GaussLegendre(Function(x As Double) x, 0.0, 1.0, 0UI)
        Catch e As QuadException
            Console.WriteLine("error kind = " & e.Kind.ToString() & ", field = " & e.Field)
        End Try
    End Sub
End Module
