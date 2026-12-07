class org.aswing.KeyboardManager
{
   var checkMissedUpTimer;
   var keySequence;
   var keymaps;
   var selfKeyMap;
   static var instance;
   function KeyboardManager()
   {
      this.keymaps = new org.aswing.util.Vector();
      this.keySequence = new org.aswing.util.Vector();
      this.selfKeyMap = new org.aswing.KeyMap();
      this.registerKeyMap(this.selfKeyMap);
      Key.addListener({onKeyDown:org.aswing.util.Delegate.create(this,this.____onKeyDown),onKeyUp:org.aswing.util.Delegate.create(this,this.____onKeyUp)});
      this.checkMissedUpTimer = new org.aswing.util.Timer(100,true);
      this.checkMissedUpTimer.addActionListener(this.__checkMissedUp,this);
   }
   static function getInstance()
   {
      if(instance == null)
      {
         instance = new org.aswing.KeyboardManager();
      }
      return instance;
   }
   function registerKeyMap(keyMap)
   {
      if(!this.keymaps.contains(keyMap))
      {
         this.keymaps.append(keyMap);
      }
   }
   function unregisterKeyMap(keyMap)
   {
      this.keymaps.remove(keyMap);
   }
   function registerKeyAction(key, func, contex)
   {
      this.selfKeyMap.registerKeyAction(key,func,contex);
   }
   function unregisterKeyAction(key)
   {
      this.selfKeyMap.unregisterKeyAction(key);
   }
   function __onKeyDown()
   {
      var _loc5_ = Key.getCode();
      if(!this.keySequence.contains(_loc5_))
      {
         this.keySequence.append(_loc5_);
      }
      var _loc4_ = this.keymaps.size();
      var _loc2_ = 0;
      var _loc3_;
      while(_loc2_ < _loc4_)
      {
         _loc3_ = org.aswing.KeyMap(this.keymaps["get"](_loc2_));
         _loc3_.fireKeyAction(this.keySequence.toArray());
         _loc2_ = _loc2_ + 1;
      }
      if(!this.checkMissedUpTimer.isRunning())
      {
         this.checkMissedUpTimer.start();
      }
   }
   function __onKeyUp()
   {
      var _loc2_ = Key.getCode();
      this.keySequence.remove(_loc2_);
      if(this.keySequence.isEmpty())
      {
         this.checkMissedUpTimer.stop();
      }
   }
   function __checkMissedUp()
   {
      var _loc2_ = this.keySequence.size() - 1;
      while(_loc2_ >= 0)
      {
         if(!Key.isDown(this.keySequence["get"](_loc2_)))
         {
            this.keySequence.removeAt(_loc2_);
         }
         _loc2_ = _loc2_ - 1;
      }
      if(this.keySequence.isEmpty())
      {
         this.checkMissedUpTimer.stop();
      }
   }
   function ____onKeyDown()
   {
      this.__onKeyDown();
   }
   function ____onKeyUp()
   {
      this.__onKeyUp();
   }
}
