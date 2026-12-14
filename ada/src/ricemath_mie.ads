--  Ricemath_Mie: Ada port of the ricemath-mie crate. An error is a value, not an exception.
--  The unit has no float arithmetic, so SPARK is on.
package Ricemath_Mie with SPARK_Mode => On is

   Version : constant String := "0.1.1";

   type Status_Kind is (Ok, Invalid_Input, No_Value);

   type Argument_Name is
     (X, M, Mu, A, B, Work, Radius, Wavelength, N_Medium, Q, R);

   type Reason_Kind is
     (All_Weights_Zero, Bad_Index, Work_Too_Short, Not_Nonnegative,
      Not_Unit_Range, Bad_Size, Not_Positive, Order_Overflow,
      Not_Finite_Result);

   --  Same variants as the Rust Error enum.
   type Error (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok            => null;
         when Invalid_Input => Name   : Argument_Name := X;
                               Reason : Reason_Kind := Bad_Size;
         when No_Value      => Why    : Reason_Kind := Not_Finite_Result;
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

end Ricemath_Mie;
