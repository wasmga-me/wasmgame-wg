onClipEvent(enterFrame){
   if(wait)
   {
      wait--;
      if(!wait)
      {
         wait = 0;
         _parent.doSwap(2);
      }
   }
   if(swap)
   {
      used++;
      _parent.doSwap();
   }
   if(used)
   {
      used = 0;
      updateAfterEvent();
   }
}
