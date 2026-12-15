package body Ricemath_Mie.Mueller is
   use Shared.Kernel;
   procedure Element
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error)
   is
      A, B : Complex;
   begin
      Value := 0.0;
      Shared.Amplitudes (X, M, Mu, Work, A, B, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      Value :=
        (case Kind is
           when S11 => (Norm_Sqr (A) + Norm_Sqr (B)) * 0.5,
           when S12 => (Norm_Sqr (B) - Norm_Sqr (A)) * 0.5,
           when S33 => B.Re * A.Re + B.Im * A.Im,
           when S34 => B.Im * A.Re - B.Re * A.Im);
      Fault :=
        (if F.Is_Finite (Value)
         then (Kind => Ok)
         else (No_Value, Not_Finite_Result));
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Element;
   procedure Mueller_S11_Impl is new Element (S11);
   procedure Mueller_S11
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error)
   renames Mueller_S11_Impl;
   procedure Mueller_S12_Impl is new Element (S12);
   procedure Mueller_S12
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error)
   renames Mueller_S12_Impl;
   procedure Mueller_S33_Impl is new Element (S33);
   procedure Mueller_S33
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error)
   renames Mueller_S33_Impl;
   procedure Mueller_S34_Impl is new Element (S34);
   procedure Mueller_S34
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error)
   renames Mueller_S34_Impl;
end Ricemath_Mie.Mueller;
