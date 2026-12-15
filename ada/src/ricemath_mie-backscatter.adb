with Ada.Numerics;

package body Ricemath_Mie.Backscatter is
   use Kernel;
   package F renames Kernel.F;
   procedure Amplitudes
     (X      : Real;
      M      : Complex;
      Mu     : Real;
      Work   : in out Complex_Array;
      S1, S2 : out Complex;
      Fault  : out Error)
   is
      Count          : Natural;
      P0             : Real := 0.0;
      P1             : Real := 1.0;
      Next_P, Tau, C : Real;
      A, B           : Complex;
   begin
      S1 := (0.0, 0.0);
      S2 := S1;
      Fill_Work (X, M, Work, Count, Fault, Mu);
      if Fault.Kind /= Ok then
         return;
      end if;
      for N in 1 .. Count loop
         if N >= 2 then
            Next_P :=
              (Real (2 * N - 1) * Mu * P1 - Real (N) * P0) / Real (N - 1);
            P0 := P1;
            P1 := Next_P;
         end if;
         Tau := Real (N) * Mu * P1 - Real (N + 1) * P0;
         C := Real (Long_Float (2 * N + 1) / Long_Float (N * (N + 1)));
         A := Work (Work'First + N - 1);
         B := Work (Work'First + Count + N - 1);
         S1 := S1 + Scale (Scale (A, P1) + Scale (B, Tau), C);
         S2 := S2 + Scale (Scale (A, Tau) + Scale (B, P1), C);
      end loop;
      if not Is_Finite (S1) or else not Is_Finite (S2) then
         Fault := (No_Value, Not_Finite_Result);
      end if;
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Amplitudes;
   procedure Angular
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Complex;
      Fault : out Error)
   is
      S1, S2 : Complex;
   begin
      Amplitudes (X, M, Mu, Work, S1, S2, Fault);
      Value := (if Second then S2 else S1);
   end Angular;
   procedure Edge
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Complex;
      Fault : out Error)
   is
      Count : Natural;
      C     : Real;
      Pair  : Complex;
   begin
      Value := (0.0, 0.0);
      Fill_Work (X, M, Work, Count, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      for N in reverse 1 .. Count loop
         C := Real (2 * N + 1) * 0.5;
         Pair := Work (Work'First + N - 1);
         if Back then
            C := (if N mod 2 = 0 then -C else C);
            Pair := Pair - Work (Work'First + Count + N - 1);
         else
            Pair := Pair + Work (Work'First + Count + N - 1);
         end if;
         Value := Value + Scale (Pair, C);
      end loop;
      if not Is_Finite (Value) then
         Fault := (No_Value, Not_Finite_Result);
      end if;
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Edge;
   procedure Fill_Work
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Count : out Natural;
      Fault : out Error;
      Mu    : Real := 0.0)
   is
      N : Natural;
   begin
      Coeff.Terms (X, Count, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      if not Is_Finite (M)
        or else M.Re < 0.0
        or else M.Im < 0.0
        or else Modulus (M) = 0.0
        or else Modulus (M) > 1_000.0
      then
         Fault := (Invalid_Input, Ricemath_Mie.M, Bad_Index);
         return;
      end if;
      if not F.Is_Finite (Mu) or else Mu < -1.0 or else Mu > 1.0 then
         Fault := (Invalid_Input, Ricemath_Mie.Mu, Not_Unit_Range);
         return;
      end if;
      if Work'Length < 2 * Count then
         Fault := (Invalid_Input, Ricemath_Mie.Work, Work_Too_Short);
         return;
      end if;
      Coeff.Coefficients
        (X,
         M,
         Work (Work'First .. Work'First + Count - 1),
         Work (Work'First + Count .. Work'First + 2 * Count - 1),
         N,
         Fault);
   end Fill_Work;
   procedure Forward_Amplitude is new Edge (False);
   procedure Scalar
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error)
   is
      Count                      : Natural;
      Ext, Sca, G, C, W          : Real := 0.0;
      A, B, Next_A, Next_B, Back : Complex := (0.0, 0.0);
      Pi64                       : constant Long_Float := Ada.Numerics.Pi;
   begin
      Value := 0.0;
      if Kind = Optical then
         Forward_Amplitude (X, M, Work, Back, Fault);
      else
         Fill_Work (X, M, Work, Count, Fault);
      end if;
      if Fault.Kind /= Ok then
         return;
      end if;
      if Kind = Optical then
         Value := 4.0 * Back.Re / (X * X);
      else
         for N in 1 .. Count loop
            A := Work (Work'First + N - 1);
            B := Work (Work'First + Count + N - 1);
            C := Real (2 * N + 1);
            Ext := Ext + C * (A.Re + B.Re);
            if Kind in Mean_Cosine | Pressure then
               Sca := Sca + C * (Norm_Sqr (A) + Norm_Sqr (B));
               if N < Count then
                  Next_A := Work (Work'First + N);
                  Next_B := Work (Work'First + Count + N);
                  W := Real (Long_Float (N * (N + 2)) / Long_Float (N + 1));
                  G :=
                    G
                    + W
                      * (A.Re
                         * Next_A.Re
                         + A.Im * Next_A.Im
                         + B.Re * Next_B.Re
                         + B.Im * Next_B.Im);
               end if;
               W := Real (Long_Float (2 * N + 1) / Long_Float (N * (N + 1)));
               G := G + W * (A.Re * B.Re + A.Im * B.Im);
            else
               Back :=
                 Back + Scale (A - B, C * (if N mod 2 = 0 then 1.0 else -1.0));
            end if;
         end loop;
         Value :=
           (case Kind is
              when Mean_Cosine => 2.0 * G / Sca,
              when Pressure    => 2.0 * (Ext - 2.0 * G) / (X * X),
              when Backscatter => Norm_Sqr (Back) / (X * X),
              when Lidar       => 8.0 * Real (Pi64) * Ext / Norm_Sqr (Back),
              when Optical     => 0.0);
      end if;
      Fault := Scalar_Value (Value);
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Scalar;
   procedure Back_Value is new Scalar (Backscatter);
   procedure Lidar_Value is new Scalar (Lidar);
   procedure Lidar_Ratio
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error)
   renames Lidar_Value;
   procedure Q_Back
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error)
   renames Back_Value;
end Ricemath_Mie.Backscatter;
