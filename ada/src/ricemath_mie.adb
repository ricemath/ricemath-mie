package body Ricemath_Mie
  with SPARK_Mode => Off
is
   --  SPARK is off here: the text functions build unbounded strings.

   function Image (N : Natural) return String;

   function Image (N : Natural) return String is
      S : constant String := Natural'Image (N);
   begin
      return S (S'First + 1 .. S'Last);
   end Image;

   function Name_Text (N : Argument_Name) return String
   is (case N is
         when X          => "x",
         when M          => "m",
         when Mu         => "mu",
         when A          => "a",
         when B          => "b",
         when C          => "c",
         when D          => "d",
         when Work       => "work",
         when Radius     => "radius",
         when Wavelength => "wavelength",
         when N_Medium   => "n_medium",
         when Q          => "q",
         when R          => "r",
         when G          => "g",
         when U          => "u",
         when Xs         => "xs",
         when Weights    => "weights",
         when Q_Ext      => "q_ext",
         when Density    => "density");

   function Reason_Text (Reason : Reason_Kind) return String
   is (case Reason is
         when All_Weights_Zero         => "all weights are zero",
         when Bad_Index                =>
           "both parts must be finite and at least 0, the modulus greater "
           & "than 0 and at most 1000",
         when Work_Too_Short           =>
           "is shorter than the stated rule (see work_len)",
         when Not_Nonnegative          => "must be finite and at least 0",
         when Not_Unit_Range           =>
           "must be finite and between -1 and 1",
         when Bad_Size                 =>
           "must be finite and between 2^-20 and 1e4",
         when Not_Positive             => "must be finite and greater than 0",
         when Order_Overflow           => "series order exceeds u32",
         when Not_Finite_Result        =>
           "the result is not a finite value of the type",
         when Not_Open_Unit_Range      =>
           "must be finite and strictly between -1 and 1",
         when Not_Closed_Unit_Interval =>
           "must be finite and between 0 and 1");

   function Message (E : Error) return String
   is (case E.Kind is
         when Ok            => "",
         when Invalid_Input =>
           "invalid input "
           & Name_Text (E.Name)
           & ": "
           & Reason_Text (E.Reason),
         when No_Value      => "no value: " & Reason_Text (E.Why));

   function Message (E : Batch_Error) return String
   is ("length mismatch for "
       & (case E.Name is
            when Batch_M   => "m",
            when Batch_Out => "out")
       & ": expected "
       & Image (E.Expected)
       & ", got "
       & Image (E.Actual));

end Ricemath_Mie;
