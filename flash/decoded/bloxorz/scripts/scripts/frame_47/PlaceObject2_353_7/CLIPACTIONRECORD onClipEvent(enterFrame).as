onClipEvent(enterFrame){
   if(buffer9 != undefined)
   {
      readit = buffer9;
   }
   buffer9 = buffer8;
   buffer8 = buffer7;
   buffer7 = buffer6;
   buffer6 = buffer5;
   buffer5 = buffer4;
   buffer4 = buffer3;
   buffer3 = buffer2;
   buffer2 = buffer1;
   buffer1 = _parent.moves;
   digit1vara = Math.floor(readit * 0.00001);
   digit2vara = Math.floor(readit * 0.0001 - digit1vara * 10);
   digit3vara = Math.floor(readit * 0.001 - digit2vara * 10 - digit1vara * 100);
   digit4vara = Math.floor(readit * 0.01 - digit3vara * 10 - digit2vara * 100 - digit1vara * 1000);
   digit5vara = Math.floor(readit * 0.1 - digit4vara * 10 - digit3vara * 100 - digit2vara * 1000 - digit1vara * 10000);
   digit6vara = Math.floor(readit - digit5vara * 10 - digit4vara * 100 - digit3vara * 1000 - digit2vara * 10000 - digit1vara * 100000);
   digit1a.gotoAndStop(digit1vara + 1);
   if(digit1vara == 0)
   {
      digit1a.gotoAndStop(12);
   }
   digit2a.gotoAndStop(digit2vara + 1);
   if(digit1vara == 0 && digit2vara == 0)
   {
      digit2a.gotoAndStop(12);
   }
   digit3a.gotoAndStop(digit3vara + 1);
   if(digit1vara == 0 && digit2vara == 0 && digit3vara == 0)
   {
      digit3a.gotoAndStop(12);
   }
   digit4a.gotoAndStop(digit4vara + 1);
   if(digit1vara == 0 && digit2vara == 0 && digit3vara == 0 && digit4vara == 0)
   {
      digit4a.gotoAndStop(12);
   }
   digit5a.gotoAndStop(digit5vara + 1);
   if(digit1vara == 0 && digit2vara == 0 && digit3vara == 0 && digit4vara == 0 && digit5vara == 0)
   {
      digit5a.gotoAndStop(12);
   }
   digit6a.gotoAndStop(digit6vara + 1);
}
