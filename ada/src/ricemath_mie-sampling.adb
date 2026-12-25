package body Ricemath_Mie.Sampling is
   package W is new Ricemath_Mie.Floats (Long_Float);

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

   procedure Henyey_Greenstein_Phase
     (G, Mu : Unc.Measured; Result : out Unc.Output; Fault : out Error) is
   begin
      Henyey_Greenstein_Phase (G, Mu, Unc.Identity, Result, Fault);
   end Henyey_Greenstein_Phase;

   procedure Henyey_Greenstein_Phase
     (G, Mu  : Unc.Measured;
      Corr   : Unc.Correlation;
      Result : out Unc.Output;
      Fault  : out Error)
   is
      Sd    : constant Unc.Std_Devs := [G.Std_Dev, Mu.Std_Dev, 0.0];
      Value : Real;
   begin
      Result := (others => <>);
      Fault := (Kind => Ok);
      Unc.Check_Std_Devs (Sd);
      Unc.Check_Correlation (Corr);
      Henyey_Greenstein_Phase (G.Value, Mu.Value, Value, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      declare
         Wg   : constant Long_Float := Long_Float (G.Value);
         Wm   : constant Long_Float := Long_Float (Mu.Value);
         D    : constant Long_Float := 1.0 + Wg * Wg - 2.0 * Wg * Wm;
         C    : constant Long_Float := 4.0 * W.Pi * D * D * W.Sqrt (D);
         Note : Unc.Note;
      begin
         if Unc.Near (Wg, Long_Float (Sd (1)), -1.0, 1.0, True) then
            Note := (Unc.Near_Limit, Unc.Input_G);
         elsif Unc.Near (Wm, Long_Float (Sd (2)), -1.0, 1.0, False) then
            Note := (Unc.Near_Limit, Unc.Input_Mu);
         end if;
         Unc.Evaluate
           (Value,
            [(-2.0 * Wg * D - 3.0 * (1.0 - Wg * Wg) * (Wg - Wm)) / C,
             3.0 * Wg * (1.0 - Wg * Wg) / C,
             0.0],
            Note,
            Sd,
            Corr,
            Result);
      end;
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

   procedure Henyey_Greenstein_Sample
     (G, U : Unc.Measured; Result : out Unc.Output; Fault : out Error) is
   begin
      Henyey_Greenstein_Sample (G, U, Unc.Identity, Result, Fault);
   end Henyey_Greenstein_Sample;

   procedure Henyey_Greenstein_Sample
     (G, U   : Unc.Measured;
      Corr   : Unc.Correlation;
      Result : out Unc.Output;
      Fault  : out Error)
   is
      Sd    : constant Unc.Std_Devs := [G.Std_Dev, U.Std_Dev, 0.0];
      Value : Real;
   begin
      Result := (others => <>);
      Fault := (Kind => Ok);
      Unc.Check_Std_Devs (Sd);
      Unc.Check_Correlation (Corr);
      Henyey_Greenstein_Sample (G.Value, U.Value, Value, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      declare
         Wg   : constant Long_Float := Long_Float (G.Value);
         Wu   : constant Long_Float := Long_Float (U.Value);
         Grad : Unc.Wide_Gradient := [0.0, 0.0, 0.0];
         Note : Unc.Note;
      begin
         if abs Wg < 1.0E-5 then
            declare
               V : constant Long_Float := 2.0 * Wu - 1.0;
            begin
               Grad (1) := 1.5 * (1.0 - V * V);
               Grad (2) := 2.0 - 6.0 * Wg * V;
            end;
         else
            declare
               D    : constant Long_Float := 1.0 - Wg + 2.0 * Wg * Wu;
               Q    : constant Long_Float := (1.0 - Wg * Wg) / D;
               N    : constant Long_Float := 1.0 + Wg * Wg - Q * Q;
               Dq   : constant Long_Float :=
                 (-2.0 * Wg * D - (1.0 - Wg * Wg) * (2.0 * Wu - 1.0))
                 / (D * D);
               Dnum : constant Long_Float := 2.0 * Wg - 2.0 * Q * Dq;
            begin
               Grad (1) := Dnum / (2.0 * Wg) - N / (2.0 * Wg * Wg);
               Grad (2) := 2.0 * Q * Q / D;
            end;
         end if;
         if Unc.Near (Wg, Long_Float (Sd (1)), -1.0, 1.0, True) then
            Note := (Unc.Near_Limit, Unc.Input_G);
         elsif Unc.Near (Wu, Long_Float (Sd (2)), 0.0, 1.0, False) then
            Note := (Unc.Near_Limit, Unc.Input_U);
         end if;
         Unc.Evaluate (Value, Grad, Note, Sd, Corr, Result);
      end;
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

   procedure Rayleigh_Phase
     (Mu : Unc.Measured; Result : out Unc.Output; Fault : out Error) is
   begin
      Rayleigh_Phase (Mu, Unc.Identity, Result, Fault);
   end Rayleigh_Phase;

   procedure Rayleigh_Phase
     (Mu     : Unc.Measured;
      Corr   : Unc.Correlation;
      Result : out Unc.Output;
      Fault  : out Error)
   is
      Sd    : constant Unc.Std_Devs := [Mu.Std_Dev, 0.0, 0.0];
      Value : Real;
   begin
      Result := (others => <>);
      Fault := (Kind => Ok);
      Unc.Check_Std_Devs (Sd);
      Unc.Check_Correlation (Corr);
      Rayleigh_Phase (Mu.Value, Value, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      declare
         Wm   : constant Long_Float := Long_Float (Mu.Value);
         Note : Unc.Note;
      begin
         if Unc.Near (Wm, Long_Float (Sd (1)), -1.0, 1.0, False) then
            Note := (Unc.Near_Limit, Unc.Input_Mu);
         end if;
         Unc.Evaluate
           (Value,
            [3.0 * Wm / (8.0 * Long_Float (F.C_Pi)), 0.0, 0.0],
            Note,
            Sd,
            Corr,
            Result);
      end;
   end Rayleigh_Phase;

   procedure Rayleigh_Phase_Sample
     (U : Unc.Measured; Result : out Unc.Output; Fault : out Error) is
   begin
      Rayleigh_Phase_Sample (U, Unc.Identity, Result, Fault);
   end Rayleigh_Phase_Sample;

   procedure Rayleigh_Phase_Sample
     (U      : Unc.Measured;
      Corr   : Unc.Correlation;
      Result : out Unc.Output;
      Fault  : out Error)
   is
      Sd    : constant Unc.Std_Devs := [U.Std_Dev, 0.0, 0.0];
      Value : Real;
   begin
      Result := (others => <>);
      Fault := (Kind => Ok);
      Unc.Check_Std_Devs (Sd);
      Unc.Check_Correlation (Corr);
      Rayleigh_Phase_Sample (U.Value, Value, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      declare
         Wu   : constant Long_Float := Long_Float (U.Value);
         Wm   : constant Long_Float := Long_Float (Value);
         Note : Unc.Note;
      begin
         if Unc.Near (Wu, Long_Float (Sd (1)), 0.0, 1.0, False) then
            Note := (Unc.Near_Limit, Unc.Input_U);
         end if;
         Unc.Evaluate
           (Value,
            [8.0 / (3.0 * (1.0 + Wm * Wm)), 0.0, 0.0],
            Note,
            Sd,
            Corr,
            Result);
      end;
   end Rayleigh_Phase_Sample;
end Ricemath_Mie.Sampling;
