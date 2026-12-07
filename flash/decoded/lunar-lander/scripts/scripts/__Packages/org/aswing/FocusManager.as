class org.aswing.FocusManager
{
   var defaultFocusTraversalKeys;
   var defaultPolicy;
   var focusBackHolderMC;
   var focusFrontHolderMC;
   var traversing;
   static var activeWindow;
   static var currentFocusCycleRoot;
   static var focusOwner;
   static var instance;
   static var keyListener;
   static var lastFocusRecivedComponentObject;
   static var mouseListener;
   static var oldFocusOwner;
   static var FORWARD_TRAVERSAL_KEYS = 0;
   static var BACKWARD_TRAVERSAL_KEYS = 1;
   static var UP_CYCLE_TRAVERSAL_KEYS = 2;
   static var DOWN_CYCLE_TRAVERSAL_KEYS = 3;
   static var TRAVERSAL_KEY_LENGTH = DOWN_CYCLE_TRAVERSAL_KEYS + 1;
   static var ASWING_TAB_INDEX_START = 10000;
   static var ASWING_TAB_INDEX_END = 20000;
   static var traversalEnabled = false;
   static var justSystemTabDirection = 0;
   function FocusManager()
   {
      this.traversing = false;
      this.defaultPolicy = new org.aswing.DefaultFocusTraversalPolicy();
      this.defaultFocusTraversalKeys = [[9],[16,9],[],[]];
      if(keyListener == undefined)
      {
         keyListener = {onKeyDown:org.aswing.util.Delegate.create(org.aswing.FocusManager,__onKeyDown)};
         if(traversalEnabled)
         {
            Key.addListener(keyListener);
         }
      }
      if(mouseListener == undefined)
      {
         mouseListener = {onMouseDown:org.aswing.util.Delegate.create(org.aswing.FocusManager,__onMouseDown)};
         Mouse.addListener(mouseListener);
      }
      Key.removeListener(keyListener);
      Mouse.removeListener(mouseListener);
      this.focusFrontHolderMC = _root.createEmptyMovieClip("aswing_focusFrontHolderMC",org.aswing.util.DepthManager.getNextAvailableDepth(_root));
      this.focusFrontHolderMC.onPress = function()
      {
      };
      this.focusFrontHolderMC.tabEnabled = true;
      this.focusBackHolderMC = _root.createEmptyMovieClip("aswing_focusBackHolderMC",org.aswing.util.DepthManager.getNextAvailableDepth(_root));
      this.focusBackHolderMC.onPress = function()
      {
      };
      this.focusBackHolderMC.tabEnabled = true;
   }
   function receiveFocus(obj)
   {
      lastFocusRecivedComponentObject.tabEnabled = false;
      obj.tabEnabled = true;
      if(justSystemTabDirection == 0)
      {
         if(eval(Selection.getFocus()) != obj)
         {
         }
      }
      else if(justSystemTabDirection < 0)
      {
      }
      lastFocusRecivedComponentObject = obj;
      var dir = justSystemTabDirection;
      justSystemTabDirection = 0;
      return dir;
   }
   static function __onMouseDown()
   {
      instance.__noticeWhenMouseDown();
   }
   static function __onKeyDown()
   {
      if(Key.isDown(9))
      {
         if(Key.isDown(16))
         {
            justSystemTabDirection = -1;
         }
         else
         {
            justSystemTabDirection = 1;
         }
      }
      else
      {
         justSystemTabDirection = 0;
      }
      var _loc1_ = instance.getFocusOwner();
      var _loc3_ = _loc1_.getFocusTraversalKeys(FORWARD_TRAVERSAL_KEYS);
      var _loc4_ = _loc1_.getFocusTraversalKeys(BACKWARD_TRAVERSAL_KEYS);
      var _loc5_ = _loc1_.getFocusTraversalKeys(UP_CYCLE_TRAVERSAL_KEYS);
      var _loc2_ = _loc1_.getFocusTraversalKeys(DOWN_CYCLE_TRAVERSAL_KEYS);
      if(isDownAll(_loc5_))
      {
         instance.setTraversing(true);
         instance.upFocusCycle();
      }
      else if(isDownAll(_loc2_))
      {
         instance.setTraversing(true);
         instance.downFocusCycle();
      }
      else if(isDownAll(_loc4_))
      {
         instance.setTraversing(true);
         instance.focusPrevious();
      }
      else if(isDownAll(_loc3_))
      {
         instance.setTraversing(true);
         instance.focusNext();
      }
   }
   static function isDownAll(keys)
   {
      if(keys.length <= 0 || keys == null)
      {
         return false;
      }
      var _loc1_ = 0;
      while(_loc1_ < keys.length)
      {
         if(!Key.isDown(keys[_loc1_]))
         {
            return false;
         }
         _loc1_ = _loc1_ + 1;
      }
      return true;
   }
   function __noticeWhenMouseDown()
   {
      this.traversing = false;
      this.getFocusOwner().clearFocusGraphicsByUI();
   }
   function isTraversing()
   {
      return this.traversing;
   }
   function setTraversing(b)
   {
      this.traversing = b;
   }
   static function disableTraversal()
   {
      Key.removeListener(keyListener);
      traversalEnabled = false;
   }
   static function enableTraversal()
   {
      Key.removeListener(keyListener);
      Key.addListener(keyListener);
      traversalEnabled = true;
   }
   static function isTraversalEnabled()
   {
      return traversalEnabled;
   }
   static function getCurrentManager()
   {
      if(instance == null)
      {
         instance = new org.aswing.FocusManager();
      }
      return instance;
   }
   static function setCurrentManager(newManager)
   {
      if(newManager == null)
      {
         newManager = new org.aswing.FocusManager();
      }
      instance = newManager;
   }
   static function getFocusedComponent()
   {
      return focusOwner;
   }
   static function getPreviousFocusedComponent()
   {
      return oldFocusOwner;
   }
   function getFocusOwner()
   {
      return focusOwner;
   }
   function setFocusOwner(newFocusOwner)
   {
      var _loc4_ = false;
      var _loc3_;
      if(newFocusOwner == null || newFocusOwner.isFocusable())
      {
         oldFocusOwner = this.getFocusOwner();
         focusOwner = newFocusOwner;
         if(newFocusOwner != null && (this.getCurrentFocusCycleRoot() == null || !newFocusOwner.isFocusCycleRootOfContainer(this.getCurrentFocusCycleRoot())))
         {
            _loc3_ = newFocusOwner.getFocusCycleRootAncestor();
            if(_loc3_ == null && newFocusOwner instanceof org.aswing.JWindow)
            {
               _loc3_ = org.aswing.Container(newFocusOwner);
            }
            if(_loc3_ != null)
            {
               this.setCurrentFocusCycleRoot(_loc3_);
            }
         }
      }
   }
   function getActiveWindow()
   {
      return activeWindow;
   }
   function setActiveWindow(newActiveWindow)
   {
      activeWindow = newActiveWindow;
   }
   function getCurrentFocusCycleRoot()
   {
      return currentFocusCycleRoot;
   }
   function setCurrentFocusCycleRoot(root)
   {
      currentFocusCycleRoot = root;
   }
   function focusNextOfComponent(aComponent)
   {
      if(aComponent != null)
      {
         aComponent.transferFocus();
      }
   }
   function focusPreviousOfComponent(aComponent)
   {
      if(aComponent != null)
      {
         aComponent.transferFocusBackward();
      }
   }
   function upFocusCycleOfComponent(aComponent)
   {
      if(aComponent != null)
      {
         aComponent.transferFocusUpCycle();
      }
   }
   function downFocusCycleOfContainer(aContainer)
   {
      if(aContainer != null && aContainer.isFocusCycleRoot())
      {
         aContainer.transferFocusDownCycle();
      }
   }
   function focusNext()
   {
      this.focusNextOfComponent(this.getFocusOwner());
   }
   function focusPrevious()
   {
      this.focusPreviousOfComponent(this.getFocusOwner());
   }
   function upFocusCycle()
   {
      this.upFocusCycleOfComponent(this.getFocusOwner());
   }
   function downFocusCycle()
   {
      var _loc2_ = this.getFocusOwner();
      if(_loc2_ instanceof org.aswing.Container)
      {
         this.downFocusCycleOfContainer(org.aswing.Container(_loc2_));
      }
   }
   function getDefaultFocusTraversalPolicy()
   {
      return this.defaultPolicy;
   }
   function setDefaultFocusTraversalPolicy(newDefaultPolicy)
   {
      if(newDefaultPolicy != null)
      {
         this.defaultPolicy = newDefaultPolicy;
      }
   }
   function getDefaultFocusTraversalKeys(id)
   {
      return this.defaultFocusTraversalKeys[id].concat();
   }
   function setDefaultFocusTraversalKeys(id, keys)
   {
      if(id >= 0 && id < TRAVERSAL_KEY_LENGTH)
      {
         this.defaultFocusTraversalKeys[id] = keys.concat();
      }
   }
}
