class org.aswing.util.EnterFrameEventDispatcher
{
   var dispatcher;
   var tickerMC;
   static var instance;
   static var ON_ENTER_FRAME = "onEnterFrame";
   function EnterFrameEventDispatcher()
   {
      this.dispatcher = new org.aswing.EventDispatcher();
      if(this.tickerMC == null)
      {
         this.tickerMC = org.aswing.ElementCreater.getInstance().createMC(_root);
         this.tickerMC.onEnterFrame = org.aswing.util.Delegate.create(this,this.onEnterFrame);
      }
   }
   static function getInstance()
   {
      if(instance == null)
      {
         instance = new org.aswing.util.EnterFrameEventDispatcher();
      }
      return instance;
   }
   static function addEventListener(funcOrLis, obj)
   {
      return !(funcOrLis instanceof Function) ? getInstance().dispatcher.addEventListener(funcOrLis) : getInstance().dispatcher.addEventListener(ON_ENTER_FRAME,funcOrLis,obj);
   }
   static function removeEventListener(listener)
   {
      getInstance().dispatcher.removeEventListener(listener);
   }
   function onEnterFrame()
   {
      this.dispatcher.dispatchEvent(new org.aswing.Event(org.aswing.util.EnterFrameEventDispatcher,ON_ENTER_FRAME));
   }
}
