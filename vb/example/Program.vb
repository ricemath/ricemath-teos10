Imports System.Globalization
Imports RiceMath.Teos10

Module Example
    Function R(x As Double) As String
        Return x.ToString("R", CultureInfo.InvariantCulture)
    End Function

    Sub Main()
        Dim q As NSquaredProfile(Of Double) = Teos10.NSquaredProfile(New Double() {35.0, 35.1}, New Double() {10.0, 9.0}, New Double() {0.0, 10.0}, 9.81)
        Console.WriteLine(q.N2.Length)
        ' A plain call: numbers in, one number out.
        Dim plain As Double = Teos10.RhoT(35.0, 10.0, 1000.0)
        Console.WriteLine("plain: " & R(plain))

        ' A call with a standard deviation for each input.
        Dim sure As Result = Teos10.RhoT(New Measured(35.0, 0.1), New Measured(10.0, 0.05), New Measured(1000.0, 1.0))
        Console.WriteLine("uncertain: " & R(sure.Value) & " +/- " & R(sure.StdDev))

        ' A note: an input is near the limit of its range.
        Dim near As Result = Teos10.RhoT(New Measured(0.1, 1.0), Measured.Exact(10.0), Measured.Exact(1000.0))
        Console.WriteLine("note: " & near.Warnings(0))

        ' A rejected input: the exception has the kind and the field.
        Try
            Teos10.RhoT(-1.0, 10.0, 0.0)
        Catch e As Teos10Exception
            Console.WriteLine(e.Kind.ToString() & " in " & e.Field & ": " & e.Reason)
        End Try
    End Sub
End Module
