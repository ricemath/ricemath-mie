with Ricemath_Mie.Floats;

package body Ricemath_Mie.Uncertain is
   package W is new Ricemath_Mie.Floats (Long_Float);
   package R_Float is new Ricemath_Mie.Floats (Real);

   --  A step up to this fraction of u is a corner.
   Corner_Fraction : constant Long_Float := 0.01;
   Max_Modulus     : constant Long_Float := 1_000.0;
   Infinity        : constant Long_Float := Long_Float'Last;

   function Number (Value : Real) return String;
   function Combine
     (G : Wide_Gradient; U : Wide_Gradient; R : Correlation) return Long_Float;
   function Finite (Item : Wide_Gradient) return Boolean;
   function Propagate_One
     (S : Spec; U : Wide_Gradient; R : Correlation) return Output;

   procedure Check_Correlation (R : Correlation) is
      L : array (1 .. Input_Count, 1 .. Input_Count) of Long_Float :=
        [others => [others => 0.0]];
      S : Long_Float;

      procedure Bad (Reason : String);

      procedure Bad (Reason : String) is
      begin
         raise Correlation_Error with "correlation matrix " & Reason;
      end Bad;
   begin
      for I in R'Range (1) loop
         for J in R'Range (2) loop
            if not R_Float.Is_Finite (R (I, J))
              or else R (I, J) < -1.0
              or else R (I, J) > 1.0
            then
               Bad ("has an entry outside -1..1");
            end if;
         end loop;
      end loop;
      for I in R'Range (1) loop
         if R (I, I) /= 1.0 then
            Bad ("has a diagonal other than 1");
         end if;
         for J in 1 .. I - 1 loop
            if R (I, J) /= R (J, I) then
               Bad ("is not symmetric");
            end if;
         end loop;
      end loop;
      --  Cholesky with a tolerance: a tiny negative pivot is rounding.
      for I in 1 .. Input_Count loop
         for J in 1 .. I loop
            S := Long_Float (R (I, J));
            for K in 1 .. J - 1 loop
               S := S - L (I, K) * L (J, K);
            end loop;
            if I = J then
               if S < -1.0E-12 then
                  Bad ("is not positive semidefinite");
               elsif S > 0.0 then
                  L (I, I) := W.Sqrt (S);
               end if;
            elsif L (J, J) > 1.0E-6 then
               L (I, J) := S / L (J, J);
            elsif S < -1.0E-9 or else S > 1.0E-9 then
               Bad ("is not positive semidefinite");
            end if;
         end loop;
      end loop;
   end Check_Correlation;

   procedure Check_Std_Devs (Sd : Std_Devs) is
   begin
      for I in Sd'Range loop
         if not R_Float.Is_Finite (Sd (I)) or else Sd (I) < 0.0 then
            raise Std_Dev_Error
              with
                "std_dev of input "
                & Image (Input_Name'Val (I - 1))
                & " is negative, infinite or NaN";
         end if;
      end loop;
   end Check_Std_Devs;

   --  sqrt (sum g_i g_j u_i u_j r_ij), all in Long_Float.
   function Combine
     (G : Wide_Gradient; U : Wide_Gradient; R : Correlation) return Long_Float
   is
      V : Long_Float := 0.0;
   begin
      for I in G'Range loop
         for J in G'Range loop
            V := V + (G (I) * G (J)) * (U (I) * U (J)) * Long_Float (R (I, J));
         end loop;
      end loop;
      return (if V > 0.0 then W.Sqrt (V) else 0.0);
   end Combine;

   function Deviation (Item : Output) return Real is
   begin
      if Item.Reason /= Is_Available then
         raise Unavailable_Error with "unavailable: " & Reason_Text (Item);
      end if;
      return Item.Std_Dev;
   end Deviation;

   procedure Evaluate
     (Value   : Real;
      Grad    : Wide_Gradient;
      Warning : Note;
      Sd      : Std_Devs;
      R       : Correlation;
      Result  : out Output)
   is
      Spec : Uncertain.Spec;
   begin
      Spec.Value := Value;
      Spec.Grad := Grad;
      Spec.Warning := Warning;
      declare
         Out_List : constant Output_Array := Propagate ([Spec], Sd, R);
      begin
         Result := Out_List (Out_List'First);
      end;
   end Evaluate;

   function Finite (Item : Wide_Gradient) return Boolean is
   begin
      for V of Item loop
         if not W.Is_Finite (V) then
            return False;
         end if;
      end loop;
      return True;
   end Finite;

   function Image (Name : Input_Name) return String
   is (case Name is
         when Input_X          => "x",
         when Input_M_Re       => "m_re",
         when Input_M_Im       => "m_im",
         when Input_M          => "m",
         when Input_G          => "g",
         when Input_Mu         => "mu",
         when Input_U          => "u",
         when Input_Q          => "q",
         when Input_Radius     => "radius",
         when Input_C          => "c",
         when Input_Wavelength => "wavelength",
         when Input_N_Medium   => "n_medium",
         when Input_Q_Ext      => "q_ext",
         when Input_Density    => "density");

   function Image (Item : Output) return String is
      Base : constant String :=
        Number (Nominal (Item)) & " +/- " & Number (Deviation (Item));
   begin
      if Item.Note.Kind = Near_Limit then
         return Base & " (near_limit: " & Image (Item.Note.Input) & ")";
      end if;
      return Base;
   end Image;

   function Near
     (Value, Sd, Lo, Hi : Long_Float; Open : Boolean) return Boolean
   is
      Below : constant Long_Float := Value - 2.0 * Sd;
      Above : constant Long_Float := Value + 2.0 * Sd;
   begin
      return
        Below < Lo
        or else (Open and then Below <= Lo)
        or else Above > Hi
        or else (Open and then Above >= Hi);
   end Near;

   function Near_Limit_Note
     (Values : Wide_Gradient; Sd : Wide_Gradient; With_Modulus : Boolean)
      return Note is
   begin
      if Near (Values (1), Sd (1), 0.0, Infinity, True) then
         return (Near_Limit, Input_X);
      elsif Near (Values (2), Sd (2), 0.0, Infinity, False) then
         return (Near_Limit, Input_M_Re);
      elsif Near (Values (3), Sd (3), 0.0, Infinity, False) then
         return (Near_Limit, Input_M_Im);
      elsif With_Modulus
        and then Near
                   (W.Hypot (Values (2), Values (3)),
                    W.Hypot (Sd (2), Sd (3)),
                    -Infinity,
                    Max_Modulus,
                    False)
      then
         return (Near_Limit, Input_M);
      end if;
      return (others => <>);
   end Near_Limit_Note;

   function Nominal (Item : Output) return Real is
   begin
      if Item.Reason /= Is_Available then
         raise Unavailable_Error with "unavailable: " & Reason_Text (Item);
      end if;
      return Item.Value;
   end Nominal;

   function Number (Value : Real) return String is
      Text : constant String := Long_Float'Image (Long_Float (Value));
   begin
      return
        (if Text (Text'First) = ' '
         then Text (Text'First + 1 .. Text'Last)
         else Text);
   end Number;

   function Propagate
     (Specs : Spec_Array; Sd : Std_Devs; R : Correlation := Identity)
      return Output_Array
   is
      U      : Wide_Gradient;
      Result : Output_Array (Specs'Range);
      Left   : Natural := 0;
   begin
      Check_Std_Devs (Sd);
      Check_Correlation (R);
      for I in U'Range loop
         U (I) := Long_Float (Sd (I));
      end loop;
      for K in Specs'Range loop
         Result (K) := Propagate_One (Specs (K), U, R);
         if Result (K).Reason = Is_Available then
            Left := Left + 1;
         end if;
      end loop;
      if Left = 0 and then Specs'Length > 0 then
         raise Unavailable_Error
           with "unavailable: " & Reason_Text (Result (Result'First));
      end if;
      return Result;
   end Propagate;

   function Propagate_One
     (S : Spec; U : Wide_Gradient; R : Correlation) return Output
   is
      Result : Output;
      Count  : constant Natural := S.Side_Count;
      Sel    : constant Wide_Gradient :=
        (if Count > 0 then S.Sides (1).Grad else S.Grad);
      Max_U  : Long_Float := Combine (Sel, U, R);
      Step   : Long_Float := 0.0;
      Std    : Long_Float;
      Scale  : Long_Float := 1.0;
   begin
      Result.Seam := S.Seam;
      Result.Note := S.Warning;
      if not Finite (Sel) then
         Result.Reason := Gradient_Not_Finite;
         return Result;
      end if;
      for K in 1 .. Count loop
         if not Finite (S.Sides (K).Grad) then
            Result.Reason := Gradient_Not_Finite;
            return Result;
         end if;
         Max_U := W.Max (Max_U, Combine (S.Sides (K).Grad, U, R));
         Step := W.Max (Step, abs (S.Sides (K).Value - S.Sides (1).Value));
      end loop;
      Std := Combine (Sel, U, R);
      if Count > 1 then
         if Step > Corner_Fraction * Max_U then
            Result.Reason := Jump;
            return Result;
         end if;
         Std := Max_U + Step;
         if Max_U /= 0.0 then
            Scale := Std / Max_U;
         end if;
         if Result.Note.Kind = No_Note then
            Result.Note := (Near_Limit, S.Seam);
         end if;
      end if;
      if not W.Is_Finite (Std) then
         Result.Reason := Std_Dev_Not_Finite;
         return Result;
      end if;
      Result.Value := S.Value;
      Result.Std_Dev := Real (Std);
      for I in Result.Grad'Range loop
         Result.Grad (I) := Real (Sel (I) * Scale);
      end loop;
      Result.Reason := Is_Available;
      return Result;
   end Propagate_One;

   function Reason_Text (Item : Output) return String
   is (case Item.Reason is
         when Is_Available        => "",
         when Jump                =>
           "the output jumps at " & Image (Item.Seam),
         when Gradient_Not_Finite => "the derivative is not finite",
         when Std_Dev_Not_Finite  => "the std_dev is not finite");
end Ricemath_Mie.Uncertain;
