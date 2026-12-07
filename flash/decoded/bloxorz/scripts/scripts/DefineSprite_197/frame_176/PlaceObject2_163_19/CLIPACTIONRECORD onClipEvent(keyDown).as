onClipEvent(keyDown){
   nextbutton = String.fromCharCode(Key.getAscii());
   allowed = "1234567890";
   if(allowed.indexOf(nextbutton) != -1 && code[5] == " ")
   {
      j = 0;
      while(j < 6)
      {
         spot = j;
         if(code[j] == " ")
         {
            code[j] = nextbutton;
            break;
         }
         j++;
      }
   }
}
