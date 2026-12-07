class org.aswing.util.EnterFrameImpulser extends org.aswing.util.AbstractImpulser implements org.aswing.util.Impulser
{
   var fireActionEvent;
   var isInitalFire;
   var listener;
   var repeats;
   var tickCount;
   function EnterFrameImpulser(delay, repeats)
   {
      super(delay,repeats);
   }
   function start()
   {
      this.isInitalFire = true;
      this.tickCount = 0;
      this.listener = org.aswing.util.EnterFrameEventDispatcher.addEventListener(this.onEnterFrame,this);
   }
   function isRunning()
   {
      return this.listener != null;
   }
   function stop()
   {
      org.aswing.util.EnterFrameEventDispatcher.removeEventListener(this.listener);
      delete this.listener;
      this.listener = null;
   }
   function restart()
   {
      stop();
      this.start();
   }
   function onEnterFrame()
   {
      if(this.isInitalFire && this.tickCount >= this.getInitialDelay())
      {
         this.isInitalFire = false;
         if(this.repeats)
         {
            this.tickCount = 0;
         }
         else
         {
            stop();
         }
         this.fireActionEvent();
      }
      else if(!this.isInitalFire && this.tickCount >= this.getDelay())
      {
         this.fireActionEvent();
         this.tickCount = 0;
      }
      this.tickCount++;
   }
}
