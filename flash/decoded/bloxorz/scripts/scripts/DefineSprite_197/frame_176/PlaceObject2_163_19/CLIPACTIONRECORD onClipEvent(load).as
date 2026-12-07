onClipEvent(load){
   code = [" "," "," "," "," "," "," "];
   numberframe = function(digitnumber)
   {
      if(code[digitnumber - 1] == " ")
      {
         frame = 10;
         if(code[digitnumber - 2] == " ")
         {
            frame = 11;
         }
      }
      else
      {
         frame = Number(code[digitnumber - 1]);
      }
      this["digit" + digitnumber].gotoAndStop(frame + 1);
   };
}
