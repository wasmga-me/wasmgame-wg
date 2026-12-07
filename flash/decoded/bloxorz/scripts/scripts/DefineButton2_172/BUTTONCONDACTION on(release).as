on(release){
   temp1 = passcoder.code.toString();
   realcode = temp1.charAt(0) + temp1.charAt(2) + temp1.charAt(4) + temp1.charAt(6) + temp1.charAt(8) + temp1.charAt(10);
   i = 0;
   while(i < _parent.levelcodes.length)
   {
      if(realcode == _parent.levelcodes[i + 1])
      {
         _global.level = i + 1;
         gotoAndPlay(187);
      }
      i++;
   }
}
