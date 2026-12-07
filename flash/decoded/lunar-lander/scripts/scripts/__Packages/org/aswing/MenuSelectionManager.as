class org.aswing.MenuSelectionManager extends org.aswing.EventDispatcher
{
   var addEventListener;
   var createEventObj;
   var dispatchEvent;
   var keyListener;
   var keyListenerWorking;
   var selection;
   static var instance;
   static var ON_STATE_CHANGED = "onStateChanged";
   function MenuSelectionManager()
   {
      super();
      this.selection = new org.aswing.util.Vector();
      this.keyListener = new Object();
      this.keyListener.onKeyDown = org.aswing.util.Delegate.create(this,this.__onMSMKeyDown);
      this.keyListenerWorking = false;
   }
   static function defaultManager()
   {
      if(instance == null)
      {
         instance = new org.aswing.MenuSelectionManager();
      }
      return instance;
   }
   static function setDefaultManager(m)
   {
      instance = m;
   }
   function setSelectedPath(path)
   {
      var _loc2_;
      var _loc5_;
      var _loc8_ = this.selection.size();
      var _loc6_ = 0;
      if(path == null)
      {
         path = new Array();
      }
      _loc2_ = 0;
      _loc5_ = path.length;
      while(_loc2_ < _loc5_)
      {
         if(!(_loc2_ < _loc8_ && this.selection["get"](_loc2_) == path[_loc2_]))
         {
            break;
         }
         _loc6_ = _loc6_ + 1;
         _loc2_ = _loc2_ + 1;
      }
      _loc2_ = _loc8_ - 1;
      var _loc7_;
      while(_loc2_ >= _loc6_)
      {
         _loc7_ = org.aswing.MenuElement(this.selection["get"](_loc2_));
         this.selection.removeAt(_loc2_);
         _loc7_.menuSelectionChanged(false);
         _loc2_ = _loc2_ - 1;
      }
      _loc2_ = _loc6_;
      _loc5_ = path.length;
      var _loc3_;
      while(_loc2_ < _loc5_)
      {
         _loc3_ = org.aswing.MenuElement(path[_loc2_]);
         if(_loc3_ != null)
         {
            this.selection.append(_loc3_);
            _loc3_.menuSelectionChanged(true);
         }
         _loc2_ = _loc2_ + 1;
      }
      if(_loc6_ < path.length - 1 || _loc8_ != path.length)
      {
         this.fireStateChanged();
      }
      if(this.selection.size() == 0)
      {
         if(this.keyListenerWorking)
         {
            Key.removeListener(this.keyListener);
            this.keyListenerWorking = false;
         }
      }
      else if(!this.keyListenerWorking)
      {
         Key.addListener(this.keyListener);
         this.keyListenerWorking = true;
      }
   }
   function addChangeListener(func, obj)
   {
      return this.addEventListener(ON_STATE_CHANGED,func,obj);
   }
   function getSelectedPath()
   {
      return this.selection.toArray();
   }
   function clearSelectedPath()
   {
      if(this.selection.size() > 0)
      {
         this.setSelectedPath(null);
      }
   }
   function isComponentPartOfCurrentMenu(c)
   {
      var _loc2_;
      if(this.selection.size() > 0)
      {
         _loc2_ = org.aswing.MenuElement(this.selection["get"](0));
         return this.isComponentPartOfMenu(_loc2_,c);
      }
      return false;
   }
   function isNavigatingKey(code)
   {
      return this.isPageNavKey(code) || this.isItemNavKey(code);
   }
   function isPageNavKey(code)
   {
      return this.isPrevPageKey(code) || this.isNextPageKey(code);
   }
   function isItemNavKey(code)
   {
      return this.isPrevItemKey(code) || this.isNextItemKey(code);
   }
   function isPrevPageKey(code)
   {
      return code == 37;
   }
   function isPrevItemKey(code)
   {
      return code == 38;
   }
   function isNextPageKey(code)
   {
      return code == 39;
   }
   function isNextItemKey(code)
   {
      return code == 40;
   }
   function isEnterKey(code)
   {
      return code == 13;
   }
   function isEscKey(code)
   {
      return code == 9 || code == 27;
   }
   function nextSubElement(parent, sub)
   {
      return this.besideSubElement(parent,sub,1);
   }
   function prevSubElement(parent, sub)
   {
      return this.besideSubElement(parent,sub,-1);
   }
   function besideSubElement(parent, sub, dir)
   {
      if(parent == null || sub == null)
      {
         return null;
      }
      var _loc2_ = parent.getSubElements();
      var _loc1_ = org.aswing.util.ArrayUtils.indexInArray(_loc2_,sub);
      if(_loc1_ < 0)
      {
         return null;
      }
      _loc1_ += dir;
      if(_loc1_ >= _loc2_.length)
      {
         _loc1_ = 0;
      }
      else if(_loc1_ < 0)
      {
         _loc1_ = _loc2_.length - 1;
      }
      return org.aswing.MenuElement(_loc2_[_loc1_]);
   }
   function isComponentPartOfMenu(root, c)
   {
      var _loc4_;
      var _loc2_;
      var _loc5_;
      if(root == null)
      {
         return false;
      }
      if(root.getMenuComponent() == c)
      {
         return true;
      }
      _loc4_ = root.getSubElements();
      _loc2_ = 0;
      _loc5_ = _loc4_.length;
      var _loc3_;
      while(_loc2_ < _loc5_)
      {
         _loc3_ = org.aswing.MenuElement(_loc4_[_loc2_]);
         if(_loc3_ != null && this.isComponentPartOfMenu(_loc3_,c))
         {
            return true;
         }
         _loc2_ = _loc2_ + 1;
      }
      return false;
   }
   function fireStateChanged()
   {
      this.dispatchEvent(this.createEventObj(ON_STATE_CHANGED));
   }
   function __onMSMKeyDown()
   {
      if(this.selection.size() == 0)
      {
         return undefined;
      }
      var _loc2_ = Key.getCode();
      if(this.isEscKey(_loc2_))
      {
         this.setSelectedPath(null);
         return undefined;
      }
      var _loc3_ = org.aswing.MenuElement(this.selection.last());
      _loc3_.processKeyEvent(Key.getCode());
   }
}
