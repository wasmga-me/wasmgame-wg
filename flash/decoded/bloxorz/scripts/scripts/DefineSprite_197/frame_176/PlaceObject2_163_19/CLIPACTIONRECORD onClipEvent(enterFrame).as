onClipEvent(enterFrame){
   i = 1;
   while(i < 7)
   {
      numberframe(i);
      i++;
   }
   if(Key.isDown(8) || Key.isDown(46))
   {
      if(!pusheded)
      {
         pusheded = true;
         j = 1;
         while(j < 7)
         {
            if(code[j] == " ")
            {
               code[j - 1] = " ";
               break;
            }
            j++;
         }
      }
   }
   else
   {
      pusheded = false;
   }
}
