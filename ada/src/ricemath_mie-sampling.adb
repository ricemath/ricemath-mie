package body Ricemath_Mie.Sampling is
   function Open_G (G : Real) return Boolean
   is (F.Is_Finite (G) and then G > -1.0 and then G < 1.0);

   function Unit_Mu (Mu : Real) return Boolean
   is (F.Is_Finite (Mu) and then Mu >= -1.0 and then Mu <= 1.0);

   function Unit_U (U : Real) return Boolean
   is (F.Is_Finite (U) and then U >= 0.0 and then U <= 1.0);

   procedure Finish (V : Real; Value : out Real; Fault : out Error);

   procedure Finish (V : Real; Value : out Real; Fault : out Error) is
   begin
      Value := V;
      Fault :=
        (if F.Is_Finite (V)
         then (Kind => Ok)
         else (No_Value, Not_Finite_Result));
   end Finish;

   procedure Henyey_Greenstein_Phase
     (G, Mu : Real; Value : out Real; Fault : out Error) is
   begin
      Value := 0.0;
      if not Open_G (G) then
         Fault := (Invalid_Input, Ricemath_Mie.G, Not_Open_Unit_Range);
      elsif not Unit_Mu (Mu) then
         Fault := (Invalid_Input, Ricemath_Mie.Mu, Not_Unit_Range);
      else
         declare
            D : constant Real := (1.0 - G) * (1.0 - G) + 2.0 * G * (1.0 - Mu);
         begin
            Finish
              ((1.0 - G * G) / (4.0 * F.Pi * D * F.Sqrt (D)), Value, Fault);
         end;
      end if;
   exception
      when Constraint_Error =>
         Value := 0.0;
         Fault := (No_Value, Not_Finite_Result);
   end Henyey_Greenstein_Phase;

   procedure Henyey_Greenstein_Sample
     (G, U : Real; Value : out Real; Fault : out Error) is
   begin
      Value := 0.0;
      if not Open_G (G) then
         Fault := (Invalid_Input, Ricemath_Mie.G, Not_Open_Unit_Range);
      elsif not Unit_U (U) then
         Fault := (Invalid_Input, Ricemath_Mie.U, Not_Closed_Unit_Interval);
      elsif U = 0.0 then
         Value := -1.0;
         Fault := (Kind => Ok);
      elsif U = 1.0 then
         Value := 1.0;
         Fault := (Kind => Ok);
      else
         declare
            V  : constant Real := 2.0 * U - 1.0;
            G2 : constant Real := G * G;
         begin
            if abs G < Real (0.001) then
               Finish (V + Real (1.5) * G * (1.0 - V * V), Value, Fault);
            else
               declare
                  Ratio : constant Real :=
                    (1.0 - G2) / (1.0 - G + 2.0 * G * U);
               begin
                  Finish
                    ((1.0 + G2 - Ratio * Ratio) / (2.0 * G), Value, Fault);
               end;
            end if;
         end;
      end if;
   exception
      when Constraint_Error =>
         Value := 0.0;
         Fault := (No_Value, Not_Finite_Result);
   end Henyey_Greenstein_Sample;

   procedure Rayleigh_Phase (Mu : Real; Value : out Real; Fault : out Error) is
   begin
      Value := 0.0;
      if not Unit_Mu (Mu) then
         Fault := (Invalid_Input, Ricemath_Mie.Mu, Not_Unit_Range);
      else
         Finish
           (Real (3.0) * (1.0 + Mu * Mu) / (Real (16.0) * F.Pi), Value, Fault);
      end if;
   exception
      when Constraint_Error =>
         Value := 0.0;
         Fault := (No_Value, Not_Finite_Result);
   end Rayleigh_Phase;

   procedure Rayleigh_Phase_Sample
     (U : Real; Value : out Real; Fault : out Error) is
   begin
      Value := 0.0;
      if not Unit_U (U) then
         Fault := (Invalid_Input, Ricemath_Mie.U, Not_Closed_Unit_Interval);
      else
         declare
            Q : constant Real := 4.0 * (2.0 * U - 1.0);
         begin
            if Q = 0.0 then
               Fault := (Kind => Ok);
            else
               declare
                  Aq : constant Real := abs Q;
                  W  : constant Real :=
                    F.Cbrt (F.Sqrt (Aq * Aq * 0.25 + 1.0) + Aq * 0.5);
                  Mu : constant Real := Aq / (W * W + 1.0 + 1.0 / (W * W));
               begin
                  Finish ((if Q < 0.0 then -Mu else Mu), Value, Fault);
               end;
            end if;
         end;
      end if;
   exception
      when Constraint_Error =>
         Value := 0.0;
         Fault := (No_Value, Not_Finite_Result);
   end Rayleigh_Phase_Sample;
end Ricemath_Mie.Sampling;
