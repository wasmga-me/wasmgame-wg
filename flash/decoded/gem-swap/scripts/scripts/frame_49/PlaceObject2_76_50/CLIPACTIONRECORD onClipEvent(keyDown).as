onClipEvent(keyDown){
   var k = Key.getCode();
   if(k == 32)
   {
      if(base.ready && !base.pause)
      {
         base.doPause(base.suspend);
      }
      else if(base.pause && base.alert == base.suspend)
      {
         base.suspend.view(true);
      }
   }
}
