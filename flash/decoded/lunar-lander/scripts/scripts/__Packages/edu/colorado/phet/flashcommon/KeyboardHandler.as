class edu.colorado.phet.flashcommon.KeyboardHandler
{
   var common;
   var currentIndex;
   var mainTabHandler;
   var tabHandlers;
   function KeyboardHandler()
   {
      this.common = _level0.common;
      this.tabHandlers = new Array();
      this.mainTabHandler = new edu.colorado.phet.flashcommon.TabHandler(true);
      this.tabHandlers.push(this.mainTabHandler);
      this.currentIndex = 0;
      _level0.keyboardHandler = this;
      Key.addListener(this);
   }
   function debug(str)
   {
      _level0.debug(str);
   }
   function getCurrentTabHandler()
   {
      return this.tabHandlers[this.currentIndex];
   }
   function getTabHandlerIndex(handler)
   {
      var _loc2_ = 0;
      while(_loc2_ < this.tabHandlers.length)
      {
         if(this.tabHandlers[_loc2_] == handler)
         {
            return _loc2_;
         }
         _loc2_ = _loc2_ + 1;
      }
      return -1;
   }
   function addTabHandler(handler)
   {
      _level0.debug("KeyboardHandler addTabHandler( " + handler.toString() + " )\n");
      this.tabHandlers.push(handler);
   }
   function removeTabHandler(handler)
   {
      _level0.debug("KeyboardHandler removeTabHandler( " + handler.toString() + " )\n");
      var _loc2_ = this.getTabHandlerIndex(handler);
      if(_loc2_ == -1)
      {
         return undefined;
      }
      var _loc3_ = this.getCurrentTabHandler() == handler;
      if(_loc3_)
      {
         handler.onRemoveFocus();
      }
      this.tabHandlers.splice(_loc2_,1);
      if(this.currentIndex >= _loc2_)
      {
         this.currentIndex--;
      }
      if(_loc3_)
      {
         this.getCurrentTabHandler().onAddFocus();
      }
   }
   function setTabHandler(newHandler)
   {
      _level0.debug("KeyboardHandler setTabHandler( " + newHandler.toString() + " )\n");
      if(newHandler == this.getCurrentTabHandler())
      {
         return undefined;
      }
      this.getCurrentTabHandler().onRemoveFocus();
      var _loc3_ = this.getTabHandlerIndex(newHandler);
      if(_loc3_ == -1)
      {
         this.addTabHandler(newHandler);
         _loc3_ = this.getTabHandlerIndex(newHandler);
      }
      this.currentIndex = _loc3_;
      newHandler.onAddFocus();
   }
   function onKeyDown()
   {
      this.getCurrentTabHandler().onKeyDown();
   }
   function onKeyUp()
   {
      this.getCurrentTabHandler().onKeyUp();
   }
}
