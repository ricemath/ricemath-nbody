Imports RiceMath.Nbody

Module Demo
    Sub Main()
        Dim mu As Double() = {1.0, 0.001}
        Dim pos As Double() = {0, 0, 0, 1, 0, 0}
        Dim acc As Double() = NBody.Accelerations(mu, pos, 0.0)
        Console.WriteLine(String.Join(" ", acc))
    End Sub
End Module
