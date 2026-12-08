class org.aswing.EventDispatcher implements org.aswing.IEventDispatcher
{
   var dispatchingEnabled;
   var listeners;
   static var ON_ACT = "onActionPerformed";
   function EventDispatcher()
   {
      this.listeners = new Array();
      this.dispatchingEnabled = true;
   }
   static function createEventListener(eventTypeOrLis, func, obj)
   {
      var _loc1_;
      var _loc2_;
      if(func != undefined)
      {
         _loc1_ = new Object();
         _loc2_ = org.aswing.util.StringUtils.castString(eventTypeOrLis);
         if(obj != undefined)
         {
            _loc1_[_loc2_] = org.aswing.util.Delegate.create(obj,func);
         }
         else
         {
            _loc1_[_loc2_] = func;
         }
         return _loc1_;
      }
      return eventTypeOrLis;
   }
   function setEventDispatchingEnabled(e)
   {
      this.dispatchingEnabled = e;
   }
   function isEventDispatchingEnabled()
   {
      return this.dispatchingEnabled;
   }
   function addEventListener(eventTypeOrLis, func, obj)
   {
      var _loc2_ = createEventListener(eventTypeOrLis,func,obj);
      this.listeners.push(_loc2_);
      return _loc2_;
   }
   function removeEventListener(listener)
   {
      org.aswing.util.ArrayUtils.removeFromArray(this.listeners,listener);
   }
   function dispatchEvent(name, event)
   {
      var _loc4_;
      var _loc5_;
      var _loc2_;
      if(this.dispatchingEnabled)
      {
         if(event == undefined)
         {
            event = org.aswing.Event(name);
            _loc4_ = event.getType();
         }
         else
         {
            _loc4_ = String(name);
         }
         _loc5_ = this.listeners.length;
         if(_loc5_ > 0)
         {
            _loc2_ = -1;
            while((_loc2_ = _loc2_ + 1) < _loc5_)
            {
               this.listeners[_loc2_][_loc4_].apply(this.listeners[_loc2_],event.getArguments());
            }
         }
      }
   }
   function fireActionEvent()
   {
      this.dispatchEvent(ON_ACT,new org.aswing.Event(this,ON_ACT,arguments));
   }
   function createEventObj(type)
   {
      return new org.aswing.Event(this,type,arguments.slice(1));
   }
}
