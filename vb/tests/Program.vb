Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Teos10

' Plain test program: the exit code is not 0 when a check fails. It calls the C# assembly from
' Visual Basic and compares with the files that the C# tests replay, at the same tolerance.
Module Program
    Private ReadOnly Failures As New List(Of String)

    Private Sub Expect(ok As Boolean, what As String)
        If Not ok Then Failures.Add(what)
    End Sub

    Private Function Root() As String
        Dim dir As String = Directory.GetCurrentDirectory()
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "capi/include/ricemath_teos10.h"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then Throw New InvalidOperationException("the repository root was not found")
        Return dir
    End Function

    Private Function Num(s As String) As Double
        Select Case s.ToLowerInvariant()
            Case "nan" : Return Double.NaN
            Case "inf", "+inf", "infinity" : Return Double.PositiveInfinity
            Case "-inf", "-infinity" : Return Double.NegativeInfinity
            Case Else : Return Double.Parse(s, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function Eps(isSingle As Boolean) As Double
        Return If(isSingle, Math.Pow(2, -23), Math.Pow(2, -52))
    End Function

    Private Function Columns(header As String) As Dictionary(Of String, Integer)
        Dim col As New Dictionary(Of String, Integer)
        Dim c As String() = header.Split(ControlChars.Tab)
        For i As Integer = 0 To c.Length - 1
            col(c(i)) = i
        Next
        Return col
    End Function

    ' The data lines of a tab file: comment lines are left out, the first other line is the header.
    Private Function Rows(path As String, ByRef col As Dictionary(Of String, Integer)) As List(Of String())
        Dim result As New List(Of String())
        Dim first As Boolean = True
        For Each line As String In File.ReadAllLines(path)
            If line.StartsWith("#", StringComparison.Ordinal) Then Continue For
            If first Then
                col = Columns(line)
                first = False
            Else
                result.Add(line.Split(ControlChars.Tab))
            End If
        Next
        Return result
    End Function

    Private Function Pascal(snake As String) As String
        Dim sb As New System.Text.StringBuilder()
        For Each p As String In snake.Split("_"c)
            sb.Append(Char.ToUpperInvariant(p(0))).Append(p.Substring(1))
        Next
        Return sb.ToString()
    End Function

    ' Form 1: numbers only (Double). Form 2: Single. Both replay values.tsv and values_f32.tsv.
    Private ReadOnly Plain3 As New Dictionary(Of String, Func(Of Double, Double, Double, Double)) From {
        {"rho_t", Function(a, b, c) Teos10.RhoT(a, b, c)},
        {"rho", Function(a, b, c) Teos10.Rho(a, b, c)},
        {"specvol", Function(a, b, c) Teos10.Specvol(a, b, c)},
        {"alpha", Function(a, b, c) Teos10.Alpha(a, b, c)},
        {"sound_speed", Function(a, b, c) Teos10.SoundSpeed(a, b, c)}
    }

    Private ReadOnly Single3 As New Dictionary(Of String, Func(Of Single, Single, Single, Single)) From {
        {"rho_t", Function(a, b, c) Teos10.RhoT(a, b, c)},
        {"rho", Function(a, b, c) Teos10.Rho(a, b, c)},
        {"specvol", Function(a, b, c) Teos10.Specvol(a, b, c)},
        {"alpha", Function(a, b, c) Teos10.Alpha(a, b, c)},
        {"sound_speed", Function(a, b, c) Teos10.SoundSpeed(a, b, c)}
    }

    Private Sub ReplayNumbers(file As String, isSingle As Boolean)
        Dim col As New Dictionary(Of String, Integer)
        Dim count As Integer = 0
        For Each c As String() In Rows(Path.Combine(Root(), "tests/fixtures", file), col)
            Dim name As String = c(0)
            If c(col("variant")) <> "-" OrElse Not Plain3.ContainsKey(name) Then Continue For
            If c(col("a4")) <> "-" Then Continue For
            Dim at As String = file & " " & name & " " & c(col("a1"))
            Dim err As String = c(col("error"))
            Dim y As Double = Double.NaN
            Dim thrown As Teos10Exception = Nothing
            Try
                If isSingle Then
                    y = Single3(name)(CSng(Num(c(col("a1")))), CSng(Num(c(col("a2")))), CSng(Num(c(col("a3")))))
                Else
                    y = Plain3(name)(Num(c(col("a1"))), Num(c(col("a2"))), Num(c(col("a3"))))
                End If
            Catch e As Teos10Exception
                thrown = e
            End Try
            count += 1
            If err <> "-" Then
                Dim want As ErrorKind = If(err = "NoValue", ErrorKind.NoValue, ErrorKind.InvalidInput)
                Expect(thrown IsNot Nothing AndAlso thrown.Kind = want, at & ": expected " & err)
            ElseIf thrown IsNot Nothing Then
                Failures.Add(at & ": unexpected " & thrown.Message)
            Else
                Dim o As Double = Num(c(col("o")))
                Dim bound As Double = Num(c(col("k"))) * Eps(isSingle) * Num(c(col("scale")))
                Expect(Math.Abs(y - o) <= bound, at & ": y=" & y.ToString(CultureInfo.InvariantCulture) & " o=" & o.ToString(CultureInfo.InvariantCulture))
            End If
        Next
        Expect(count > 100, file & ": only " & count & " rows replayed")
        Console.WriteLine("replayed " & count & " rows of " & file)
    End Sub

    ' Form 3: arrays. Bulk.Call takes one array for each input and gives results and a status for each row.
    Private Sub ReplayArrays()
        Dim col As New Dictionary(Of String, Integer)
        Dim sa As New List(Of Double), ct As New List(Of Double), p As New List(Of Double)
        Dim o As New List(Of Double), bound As New List(Of Double), bad As New List(Of Boolean)
        For Each c As String() In Rows(Path.Combine(Root(), "tests/fixtures/values.tsv"), col)
            If c(0) <> "rho" OrElse c(col("variant")) <> "-" OrElse c(col("a4")) <> "-" Then Continue For
            sa.Add(Num(c(col("a1")))) : ct.Add(Num(c(col("a2")))) : p.Add(Num(c(col("a3"))))
            bad.Add(c(col("error")) <> "-")
            If c(col("error")) = "-" Then
                o.Add(Num(c(col("o"))))
                bound.Add(Num(c(col("k"))) * Eps(False) * Num(c(col("scale"))))
            Else
                o.Add(Double.NaN)
                bound.Add(0.0)
            End If
        Next
        Dim n As Integer = sa.Count
        Expect(n > 20, "array rows: " & n)
        Dim result(n - 1) As Double
        Dim status(n - 1) As Integer
        Bulk.Call("rho", New Double()() {sa.ToArray(), ct.ToArray(), p.ToArray()}, result, status)
        For i As Integer = 0 To n - 1
            If bad(i) Then
                Expect(status(i) <> Bulk.StatusOk AndAlso Double.IsNaN(result(i)), "array row " & i & " has a status")
            Else
                Expect(status(i) = Bulk.StatusOk AndAlso Math.Abs(result(i) - o(i)) <= bound(i), "array row " & i & ": " & result(i).ToString(CultureInfo.InvariantCulture))
            End If
        Next
        Console.WriteLine("replayed " & n & " array rows")
        ' A method that takes a profile accepts arrays.
        Dim prof As NSquaredProfile(Of Double) = Teos10.NSquaredProfile(New Double() {35.0, 35.1, 35.2}, New Double() {10.0, 9.0, 8.0}, New Double() {0.0, 10.0, 20.0}, 9.81)
        Expect(prof.N2.Length = 2 AndAlso prof.PMid.Length = 2, "profile length")
        Dim dyn As Double() = Teos10.GeoStrfDynHeightTrapz(New Double() {35.0, 35.1, 35.2}, New Double() {10.0, 9.0, 8.0}, New Double() {0.0, 10.0, 20.0}, 20.0)
        Expect(dyn.Length = 3, "strf length")
    End Sub

    ' Form 4: a structure (Pair) with two results, replayed from ct_derivs.tsv.
    Private Sub ReplayStructure()
        Dim col As New Dictionary(Of String, Integer)
        Dim count As Integer = 0
        For Each c As String() In Rows(Path.Combine(Root(), "tests/data/ct_derivs.tsv"), col)
            If c(0) <> "ct_first_derivatives" OrElse c(col("error")) <> "-" Then Continue For
            Dim r As Pair(Of Double) = Teos10.CtFirstDerivatives(Num(c(col("sa"))), Num(c(col("a"))))
            Dim y As Double = If(c(col("component")) = "0", r.First, r.Second)
            Dim bound As Double = Num(c(col("k"))) * Eps(False) * Num(c(col("scale")))
            Expect(Math.Abs(y - Num(c(col("o")))) <= bound, "ct_first_derivatives row " & count)
            count += 1
        Next
        Expect(count > 20, "structure rows: " & count)
        Console.WriteLine("replayed " & count & " pair rows")
    End Sub

    ' Form 5: measured numbers with a standard deviation, replayed from the reference of the uncertain calls.
    Private Sub ReplayMeasured()
        Const Spread As Double = 0.01
        Dim col As New Dictionary(Of String, Integer)
        Dim count As Integer = 0
        For Each f As String() In Rows(Path.Combine(Root(), "tests/data/uncertain_reference.tsv"), col)
            If f(0) <> "sw:rho_t" Then Continue For
            Dim r As Result = Teos10.RhoT(New Measured(Num(f(1)), Spread), New Measured(Num(f(2)), Spread), New Measured(Num(f(3)), Spread))
            Dim variance As Double = 0.0
            Dim scale As Double = 0.0
            For i As Integer = 0 To 2
                Dim d As Double = Num(f(5 + i))
                scale = Math.Max(scale, Math.Abs(d))
                variance += d * d * Spread * Spread
                Expect(Math.Abs(r.Gradient(i) - d) <= 0.000000001 * Math.Abs(d) + 0.00000000001 * scale, "gradient " & i & " of " & f(0))
            Next
            Dim wantValue As Double = Num(f(4))
            Expect(Math.Abs(r.Value - wantValue) <= 0.000000001 * Math.Abs(wantValue) + 0.000000000001, "value of " & f(0))
            Dim wantStd As Double = Math.Sqrt(variance)
            Expect(Math.Abs(r.StdDev - wantStd) <= 0.000000001 * wantStd + 0.00000000001 * scale * Spread, "std dev of " & f(0))
            count += 1
        Next
        Expect(count = 5, "measured rows: " & count)
        Dim near As Result = Teos10.RhoT(New Measured(0.1, 1.0), Measured.Exact(10.0), Measured.Exact(1000.0))
        Expect(near.IsAvailable AndAlso near.Warnings.Count = 1 AndAlso near.Warnings(0) = "near_limit: sa", "the note of a near limit")
        Dim bits As Long = BitConverter.DoubleToInt64Bits(Teos10.RhoT(35.0, 10.0, 1000.0))
        Dim same As Result = Teos10.RhoT(New Measured(35.0, 0.1), New Measured(10.0, 0.05), New Measured(1000.0, 1.0))
        Expect(BitConverter.DoubleToInt64Bits(same.Value) = bits, "the value has the bits of the plain call")
        Console.WriteLine("replayed " & count & " measured rows")
    End Sub

    ' Form 6: a rejected input. The exception has the kind and the field.
    Private Sub Rejected()
        Dim e As Teos10Exception = Nothing
        Try
            Teos10.RhoT(-1.0, 10.0, 0.0)
        Catch ex As Teos10Exception
            e = ex
        End Try
        Expect(e IsNot Nothing, "no exception for a rejected input")
        If e IsNot Nothing Then
            Expect(e.Kind = ErrorKind.InvalidInput AndAlso e.Field = "sa" AndAlso e.Position.HasValue AndAlso e.Position.Value = 0 AndAlso e.Reason.Length > 0, "the exception: " & e.Message)
        End If
        Dim bad As Teos10Exception = Nothing
        Try
            Dim m As New Measured(1.0, -1.0)
        Catch ex As Teos10Exception
            bad = ex
        End Try
        Expect(bad IsNot Nothing AndAlso bad.Kind = ErrorKind.InvalidStdDev, "a negative standard deviation is rejected")
        Expect(Teos10.RhoT(35.0, 10.0, 0.0) > 1000.0, "the process goes on after an error")
    End Sub

    ' Each function name on the page is a method of the assembly.
    Private Sub PageNames()
        Dim text As String = File.ReadAllText(Path.Combine(Root(), "vb/README.md"))
        Dim names As New HashSet(Of String)
        For Each m As MethodInfo In GetType(Teos10).GetMethods(BindingFlags.Public Or BindingFlags.Static)
            names.Add(m.Name)
        Next
        Dim start As Integer = text.IndexOf(vbLf & "## Functions" & vbLf, StringComparison.Ordinal)
        Expect(start >= 0, "the page has no section Functions")
        Dim count As Integer = 0
        For Each m As Match In Regex.Matches(text.Substring(start + 1), "^### (\w+)\s*$", RegexOptions.Multiline)
            count += 1
            Expect(names.Contains(m.Groups(1).Value), "the page names " & m.Groups(1).Value & ": not in the assembly")
        Next
        Expect(count > 150, "the page has " & count & " function names")
        Console.WriteLine("checked " & count & " function names of the page")
    End Sub

    Private Sub Run(name As String, test As Action)
        Dim before As Integer = Failures.Count
        Try
            test()
        Catch e As Exception
            Failures.Add(name & ": " & e.ToString())
        End Try
        Console.WriteLine(If(Failures.Count = before, "ok: ", "FAIL: ") & name)
    End Sub

    Function Main(args As String()) As Integer
        If String.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_TEOS10_LIB")) Then
            Dim built As String = Path.Combine(Root(), "target/release", "libricemath_teos10_capi.so")
            If File.Exists(built) Then Environment.SetEnvironmentVariable("RICEMATH_TEOS10_LIB", built)
        End If
        Run("numbers (Double)", Sub() ReplayNumbers("values.tsv", False))
        Run("numbers (Single)", Sub() ReplayNumbers("values_f32.tsv", True))
        Run("arrays", AddressOf ReplayArrays)
        Run("structure (Pair)", AddressOf ReplayStructure)
        Run("measured number", AddressOf ReplayMeasured)
        Run("rejected input", AddressOf Rejected)
        Run("page names", AddressOf PageNames)
        For Each f As String In Failures.Take(30)
            Console.WriteLine("FAIL " & f)
        Next
        Console.WriteLine("vb tests: " & Failures.Count & " failures")
        Return If(Failures.Count = 0, 0, 1)
    End Function
End Module
