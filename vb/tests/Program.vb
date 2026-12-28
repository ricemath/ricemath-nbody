Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports RiceMath.Nbody

' Console tests in Visual Basic over the C# assembly. No test package is used.
' The exit code is not zero when a test fails. The data are the files that the C# tests replay.
Module Program
    Private failures As Integer = 0

    Function Main() As Integer
        Dim root As String = FindRoot()
        If String.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_NBODY_LIB")) Then
            Dim built As String = Path.Combine(root, "target", "release", "libricemath_nbody_capi.so")
            If File.Exists(built) Then Environment.SetEnvironmentVariable("RICEMATH_NBODY_LIB", built)
        End If
        Dim systems As Dictionary(Of String, Double()) = ReadSystems(root)
        Run("numbers only (energy, double)", Sub() ReplayForm(root, systems, False, "energy"))
        Run("array (accelerations, double)", Sub() ReplayForm(root, systems, False, "accelerations"))
        Run("array (momentum, double)", Sub() ReplayForm(root, systems, False, "momentum"))
        Run("Single (accelerations)", Sub() ReplayForm(root, systems, True, "accelerations"))
        Run("Single (energy)", Sub() ReplayForm(root, systems, True, "energy"))
        Run("structure (center_of_mass)", Sub() ReplayForm(root, systems, False, "center_of_mass"))
        Run("measured number", Sub() ReplayMeasured(root))
        Run("rejected input", AddressOf RejectedInput)
        Run("page names", Sub() PageNames(root))
        Return If(failures = 0, 0, 1)
    End Function

    Private Sub Run(name As String, test As Action)
        Try
            test()
            Console.WriteLine(name & ": PASS")
        Catch e As Exception
            failures += 1
            Console.WriteLine(name & ": FAIL " & e.Message)
        End Try
    End Sub

    Private Sub Require(condition As Boolean, message As String)
        If Not condition Then Throw New InvalidOperationException(message)
    End Sub

    Private Function FindRoot() As String
        Dim dir As String = Directory.GetCurrentDirectory()
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "capi", "include", "ricemath_nbody.h"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then Throw New InvalidOperationException("The repository root was not found.")
        Return dir
    End Function

    Private Function Number(s As String) As Double
        Select Case s
            Case "nan" : Return Double.NaN
            Case "inf" : Return Double.PositiveInfinity
            Case "-inf" : Return Double.NegativeInfinity
            Case Else : Return Double.Parse(s, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function Numbers(s As String) As Double()
        If s = "-" OrElse s = "" Then Return New Double() {}
        Return s.Split(","c).Select(AddressOf Number).ToArray()
    End Function

    Private Function IsData(line As String) As Boolean
        Return line.Length > 0 AndAlso Not line.StartsWith("#", StringComparison.Ordinal) AndAlso
            Not line.StartsWith("function", StringComparison.Ordinal) AndAlso
            Not line.StartsWith("system", StringComparison.Ordinal)
    End Function

    Private Function ReadSystems(root As String) As Dictionary(Of String, Double())
        Dim result As New Dictionary(Of String, Double())
        For Each line As String In File.ReadAllLines(Path.Combine(root, "tests", "fixtures", "systems.tsv"))
            If IsData(line) Then
                Dim f As String() = line.Split(vbTab(0))
                result(f(0)) = Numbers(f(2))
            End If
        Next
        Return result
    End Function

    Private Function Pack(system As Double(), isSingle As Boolean) As Double()()
        ' mu, position and velocity arrays of one system; isSingle precision rounds each value.
        Dim n As Integer = system.Length \ 7
        Dim mu(n - 1) As Double
        Dim pos(3 * n - 1) As Double
        Dim vel(3 * n - 1) As Double
        For j As Integer = 0 To n - 1
            mu(j) = system(7 * j)
            For c As Integer = 0 To 2
                pos(3 * j + c) = system(7 * j + 1 + c)
                vel(3 * j + c) = system(7 * j + 4 + c)
            Next
        Next
        Return New Double()() {mu, pos, vel}
    End Function

    Private Function ToSingle(v As Double()) As Single()
        Return v.Select(Function(x) CSng(x)).ToArray()
    End Function

    Private Function Widen(v As Single()) As Double()
        Return v.Select(Function(x) CDbl(x)).ToArray()
    End Function

    ' Calls one function of the C# class from Visual Basic. Returns the result as numbers.
    Private Function Call1(fn As String, label As String, args As Double(), system As Double(), isSingle As Boolean) As Double()
        Dim p As Double()() = Pack(system, isSingle)
        If label = "short_pos" Then p(1) = p(1).Take(Math.Max(0, p(1).Length - 3)).ToArray()
        If label = "short_vel" Then p(2) = p(2).Take(Math.Max(0, p(2).Length - 3)).ToArray()
        If isSingle Then
            Dim mu As Single() = ToSingle(p(0))
            Dim pos As Single() = ToSingle(p(1))
            Dim vel As Single() = ToSingle(p(2))
            Dim a0 As Single = If(args.Length > 0, CSng(args(0)), 0.0F)
            Select Case fn
                Case "accelerations" : Return Widen(NBody.Accelerations(mu, pos, a0))
                Case "energy" : Return New Double() {CDbl(NBody.Energy(mu, pos, vel, a0))}
            End Select
        Else
            Dim a0 As Double = If(args.Length > 0, args(0), 0.0)
            Select Case fn
                Case "accelerations" : Return NBody.Accelerations(p(0), p(1), a0)
                Case "energy" : Return New Double() {NBody.Energy(p(0), p(1), p(2), a0)}
                Case "momentum" : Return NBody.Momentum(p(0), p(2))
                Case "center_of_mass"
                    Dim r As CenterOfMassResult(Of Double) = NBody.CenterOfMass(p(0), p(1), p(2))
                    Return r.Position.Concat(r.Velocity).ToArray()
            End Select
        End If
        Throw New InvalidOperationException("no call for " & fn)
    End Function

    ' Given the reference rows of one function, when Visual Basic calls it, then each result is inside the bound of its row.
    Private Sub ReplayForm(root As String, systems As Dictionary(Of String, Double()), isSingle As Boolean, fn As String)
        Dim files As String() = If(isSingle, New String() {"cases_f32.tsv"}, New String() {"cases.tsv"})
        Dim rows As Integer = 0
        Dim previous As String = ""
        Dim result As Double() = Nothing
        Dim fault As NbodyException = Nothing
        For Each name As String In files
            For Each line As String In File.ReadAllLines(Path.Combine(root, "tests", "fixtures", name))
                If Not IsData(line) Then Continue For
                Dim f As String() = line.Split(vbTab(0))
                If f(0) <> fn OrElse f(1).StartsWith("short_a", StringComparison.Ordinal) OrElse f(1) = "short_out" Then Continue For
                Dim key As String = String.Join("/", f(0), f(1), f(2), f(3))
                If key <> previous Then
                    previous = key
                    result = Nothing
                    fault = Nothing
                    Try
                        result = Call1(fn, f(1), Numbers(f(2)), If(systems.ContainsKey(f(3)), systems(f(3)), New Double() {}), isSingle)
                    Catch e As NbodyException
                        fault = e
                    End Try
                End If
                If f(5) <> "-" Then
                    Require(fault IsNot Nothing, key & " expected " & f(5))
                    If f(5).StartsWith("InvalidInput:", StringComparison.Ordinal) Then
                        Require(fault.Kind = ErrorKind.InvalidInput AndAlso fault.Field = f(5).Substring(13), key & ": " & fault.Message)
                    Else
                        Require(fault.Kind = ErrorKind.NoValue, key & ": " & fault.Message)
                    End If
                Else
                    Require(fault Is Nothing AndAlso result IsNot Nothing, key & ": " & If(fault Is Nothing, "no result", fault.Message))
                    Dim got As Double = result(Integer.Parse(f(4), CultureInfo.InvariantCulture))
                    Dim want As Double = Number(f(6))
                    Dim bound As Double = Number(f(8)) * Math.ScaleB(1.0, If(isSingle, -23, -52)) * Number(f(7))
                    Require(Double.IsFinite(got) AndAlso Math.Abs(got - want) <= bound, key & ": " & got.ToString("R", CultureInfo.InvariantCulture) & " != " & f(6))
                End If
                rows += 1
            Next
        Next
        Require(rows > 0, "no row for " & fn)
        Console.WriteLine("  " & rows & " rows")
    End Sub

    Private Function Close(actual As Double, expected As Double, rel As Double) As Boolean
        Return Math.Abs(actual - expected) <= rel * Math.Max(Math.Abs(expected), 1.0E-300)
    End Function

    ' Given the uncertain reference table, when Visual Basic calls HillRadius with Measured values, then value, standard deviation and gradient agree.
    Private Sub ReplayMeasured(root As String)
        Dim rows As Integer = 0
        For Each line As String In File.ReadAllLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv"))
            If Not IsData(line) Then Continue For
            Dim f As String() = line.Split(vbTab(0))
            If f(0) <> "hill_radius" Then Continue For
            Dim v As Double() = Numbers(f(2))
            Dim s As Double() = Numbers(f(3))
            Dim r As MeasuredResult = NBody.HillRadius(New Measured(v(0), s(0)), New Measured(v(1), s(1)), New Measured(v(2), s(2)), New Measured(v(3), s(3)))
            Dim id As String = f(0) & " " & f(1)
            Require(Close(r.Value, Number(f(4)), 0.000000000001), id & ": value")
            Require(Close(r.StdDev, Number(f(6)), 0.0000000001), id & ": std_dev")
            Dim g As Double() = Numbers(f(5))
            Require(g.Length = r.Gradient.Count, id & ": gradient length")
            For i As Integer = 0 To g.Length - 1
                Require(Close(r.Gradient(i), g(i), 0.000000001), id & ": gradient " & i)
            Next
            rows += 1
        Next
        Require(rows > 0, "no hill_radius row")
        Dim bad As NbodyException = Nothing
        Try
            NBody.HillRadius(New Measured(1.0, -1.0), Measured.Exact(0.2), Measured.Exact(0.0003), Measured.Exact(1.3))
        Catch e As NbodyException
            bad = e
        End Try
        Require(bad IsNot Nothing AndAlso bad.Kind = ErrorKind.BadStdDev AndAlso bad.Field = "std_dev", "bad std_dev")
    End Sub

    ' Given a rejected input, when Visual Basic calls the function, then the program catches an exception with the kind and the field.
    Private Sub RejectedInput()
        Dim mu As Double() = {1.0, 1.0}
        Dim pos As Double() = {0, 0, 0, 1, 0, 0}
        Dim caught As NbodyException = Nothing
        Try
            NBody.Accelerations(mu, pos, -1.0)
        Catch e As NbodyException
            caught = e
        End Try
        Require(caught IsNot Nothing, "no exception")
        Require(caught.Kind = ErrorKind.InvalidInput AndAlso caught.Field = "softening", "kind and field: " & caught.Message)
        Dim acc As Double() = NBody.Accelerations(mu, pos, 0.0)
        Require(Math.Abs(acc(0) - 1.0) < 0.000000000001, "the next call works")
    End Sub

    ' Given the page vb/README.md, when its function headings are read, then each name is a method of the assembly.
    Private Sub PageNames(root As String)
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim methods As New HashSet(Of String)(GetType(NBody).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim count As Integer = 0
        For Each line As String In page.Split(vbLf(0))
            If line.StartsWith("### ", StringComparison.Ordinal) Then
                Dim name As String = line.Substring(4).Trim().Trim("`"c)
                If name = "error_kind" OrElse name = "error_kind_name" Then Continue For
                Dim pascal As String = String.Concat(name.Split("_"c).Select(Function(p) Char.ToUpperInvariant(p(0)) & p.Substring(1)))
                Require(methods.Contains(pascal), "the page names " & name & " but the assembly has no " & pascal)
                count += 1
            End If
        Next
        Require(count > 30, "the page lists the functions")
    End Sub
End Module
