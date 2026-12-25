--  Ricemath_Mie: Ada port of the ricemath-mie crate. An error is a value, not an exception.
--  The unit has no float arithmetic, so SPARK is on.

package Ricemath_Mie
  with SPARK_Mode => On
is

   Version : constant String := "0.1.2";

   type Status_Kind is (Ok, Invalid_Input, No_Value);

   type Argument_Name is
     (X,
      M,
      Mu,
      A,
      B,
      C,
      D,
      Work,
      Radius,
      Wavelength,
      N_Medium,
      Q,
      R,
      G,
      U,
      Q_Ext,
      Density,
      Xs,
      Weights);

   type Reason_Kind is
     (All_Weights_Zero,
      Bad_Index,
      Work_Too_Short,
      Not_Nonnegative,
      Not_Unit_Range,
      Bad_Size,
      Not_Positive,
      Order_Overflow,
      Not_Finite_Result,
      Not_Open_Unit_Range,
      Not_Closed_Unit_Interval);

   --  Same variants as the Rust Error enum.
   type Error (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            null;

         when Invalid_Input =>
            Name   : Argument_Name := X;
            Reason : Reason_Kind := Bad_Size;

         when No_Value =>
            Why : Reason_Kind := Not_Finite_Result;
      end case;
   end record;

   function Reason_Text (Reason : Reason_Kind) return String;

   --  The Rust Display text. The text of Ok is empty.
   function Message (E : Error) return String;

   type Batch_Argument is (Batch_M, Batch_Out);

   --  Same as the Rust BatchError::LengthMismatch.
   type Batch_Error is record
      Name     : Batch_Argument := Batch_M;
      Expected : Natural := 0;
      Actual   : Natural := 0;
   end record;

   function Message (E : Batch_Error) return String;

   --  Public constants of the Rust crate for one float type.
   --  SPARK is off: the unit holds float arithmetic.
   generic
      type Real is digits <>;
   package Constants with SPARK_Mode => Off is

      C_Min_Size  : constant Long_Float := 1.0 / 1_048_576.0;
      C_Max_Size  : constant Long_Float := 1.0E4;
      C_Max_Index : constant Long_Float := 1_000.0;

      --  Built from the f64 value, as the Rust code does.
      Min_Size_Parameter : constant Real := Real (C_Min_Size);
      Max_Size_Parameter : constant Real := Real (C_Max_Size);
      Max_Index_Modulus  : constant Real := Real (C_Max_Index);

      type Complex is record
         Re, Im : Real;
      end record;

   end Constants;

end Ricemath_Mie;
