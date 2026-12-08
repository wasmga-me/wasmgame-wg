class org.aswing.ContainerOrderFocusTraversalPolicy implements org.aswing.FocusTraversalPolicy
{
   var implicitDownCycleTraversal;
   static var found;
   function ContainerOrderFocusTraversalPolicy()
   {
      if(found == undefined)
      {
         found = {value:false};
      }
      this.implicitDownCycleTraversal = true;
   }
   function getComponentAfter(aContainer, aComponent)
   {
      this.checkContainerComponent(aContainer,aComponent);
      found.value = false;
      var _loc2_ = this.findComponentAfter(aContainer,aComponent,found);
      if(_loc2_ != null)
      {
         return _loc2_;
      }
      if(found.value)
      {
         _loc2_ = this.getFirstComponent(aContainer);
         return _loc2_;
      }
      return null;
   }
   function getComponentBefore(aContainer, aComponent)
   {
      this.checkContainerComponent(aContainer,aComponent);
      found.value = false;
      var _loc2_ = this.findComponentBefore(aContainer,aComponent,found);
      if(_loc2_ != null)
      {
         return _loc2_;
      }
      if(found.value)
      {
         return this.getLastComponent(aContainer);
      }
      return null;
   }
   function getFirstComponent(aContainer)
   {
      if(aContainer == null)
      {
         trace("aContainer cannot be null");
         throw new Error("aContainer cannot be null");
      }
      if(!(aContainer.isVisible() && aContainer.isDisplayable()))
      {
         return null;
      }
      if(this.accept(aContainer))
      {
         return aContainer;
      }
      var _loc8_ = aContainer.getComponentCount();
      var _loc5_ = 0;
      var _loc2_;
      var _loc3_;
      var _loc4_;
      var _loc6_;
      while(_loc5_ < _loc8_)
      {
         _loc2_ = aContainer.getComponent(_loc5_);
         if(_loc2_ instanceof org.aswing.Container && !org.aswing.Container(_loc2_).isFocusCycleRoot())
         {
            _loc3_ = null;
            _loc4_ = org.aswing.Container(_loc2_);
            if(_loc4_.isFocusTraversalPolicyProvider())
            {
               _loc6_ = _loc4_.getFocusTraversalPolicy();
               _loc3_ = _loc6_.getDefaultComponent(_loc4_);
            }
            else
            {
               _loc3_ = this.getFirstComponent(org.aswing.Container(_loc2_));
            }
            if(_loc3_ != null)
            {
               return _loc3_;
            }
         }
         else if(this.accept(_loc2_))
         {
            return _loc2_;
         }
         _loc5_ = _loc5_ + 1;
      }
      return null;
   }
   function getLastComponent(aContainer)
   {
      if(aContainer == null)
      {
         trace("aContainer cannot be null");
         throw new Error("aContainer cannot be null");
      }
      if(!(aContainer.isVisible() && aContainer.isDisplayable()))
      {
         return null;
      }
      var _loc5_ = aContainer.getComponentCount() - 1;
      var _loc2_;
      var _loc3_;
      var _loc4_;
      var _loc6_;
      while(_loc5_ >= 0)
      {
         _loc2_ = aContainer.getComponent(_loc5_);
         if(_loc2_ instanceof org.aswing.Container && !org.aswing.Container(_loc2_).isFocusCycleRoot())
         {
            _loc3_ = null;
            _loc4_ = org.aswing.Container(_loc2_);
            if(_loc4_.isFocusTraversalPolicyProvider())
            {
               _loc6_ = _loc4_.getFocusTraversalPolicy();
               _loc3_ = _loc6_.getLastComponent(_loc4_);
            }
            else
            {
               _loc3_ = this.getLastComponent(org.aswing.Container(_loc2_));
            }
            if(_loc3_ != null)
            {
               return _loc3_;
            }
         }
         else if(this.accept(_loc2_))
         {
            return _loc2_;
         }
         _loc5_ = _loc5_ - 1;
      }
      if(this.accept(aContainer))
      {
         return aContainer;
      }
      return null;
   }
   function getDefaultComponent(aContainer)
   {
      return this.getFirstComponent(aContainer);
   }
   function getInitialComponent(window)
   {
      var _loc2_ = this.getDefaultComponent(window);
      if(_loc2_ == null && window.isFocusable())
      {
         _loc2_ = window;
      }
      return _loc2_;
   }
   function setImplicitDownCycleTraversal(implicitDownCycleTraversal)
   {
      this.implicitDownCycleTraversal = implicitDownCycleTraversal;
   }
   function getImplicitDownCycleTraversal()
   {
      return this.implicitDownCycleTraversal;
   }
   function findComponentAfter(aContainer, aComponent, found)
   {
      if(!(aContainer.isVisible() && aContainer.isDisplayable()))
      {
         return null;
      }
      if(found.value)
      {
         if(this.accept(aContainer))
         {
            return aContainer;
         }
      }
      else if(aContainer == aComponent)
      {
         found.value = true;
      }
      var _loc10_ = aContainer.getComponentCount();
      var _loc5_ = 0;
      var _loc2_;
      var _loc7_;
      var _loc8_;
      var _loc6_;
      while(_loc5_ < _loc10_)
      {
         _loc2_ = aContainer.getComponent(_loc5_);
         if(_loc2_ instanceof org.aswing.Container && !org.aswing.Container(_loc2_).isFocusCycleRoot())
         {
            _loc7_ = null;
            if(org.aswing.Container(_loc2_).isFocusTraversalPolicyProvider())
            {
               _loc8_ = org.aswing.Container(_loc2_);
               _loc6_ = _loc8_.getFocusTraversalPolicy();
               if(found.value)
               {
                  _loc7_ = _loc6_.getDefaultComponent(_loc8_);
               }
               else
               {
                  found.value = _loc8_.isAncestorOf(aComponent);
                  if(found.value)
                  {
                     if(aComponent == _loc6_.getLastComponent(_loc8_))
                     {
                        _loc7_ = null;
                     }
                     else
                     {
                        _loc7_ = _loc6_.getComponentAfter(_loc8_,aComponent);
                     }
                  }
               }
            }
            else
            {
               _loc7_ = this.findComponentAfter(org.aswing.Container(_loc2_),aComponent,found);
            }
            if(_loc7_ != null)
            {
               return _loc7_;
            }
         }
         else if(found.value)
         {
            if(this.accept(_loc2_))
            {
               return _loc2_;
            }
         }
         else if(_loc2_ == aComponent)
         {
            found.value = true;
         }
         if(found.value && this.getImplicitDownCycleTraversal() && _loc2_ instanceof org.aswing.Container && org.aswing.Container(_loc2_).isFocusCycleRoot())
         {
            _loc8_ = org.aswing.Container(_loc2_);
            _loc7_ = _loc8_.getFocusTraversalPolicy().getDefaultComponent(_loc8_);
            if(_loc7_ != null)
            {
               return _loc7_;
            }
         }
         _loc5_ = _loc5_ + 1;
      }
      return null;
   }
   function findComponentBefore(aContainer, aComponent, found)
   {
      if(!(aContainer.isVisible() && aContainer.isDisplayable()))
      {
         return null;
      }
      var _loc7_ = aContainer.getComponentCount() - 1;
      var _loc2_;
      var _loc3_;
      var _loc4_;
      var _loc8_;
      while(_loc7_ >= 0)
      {
         _loc2_ = aContainer.getComponent(_loc7_);
         if(_loc2_ == aComponent)
         {
            found.value = true;
         }
         else if(_loc2_ instanceof org.aswing.Container && !org.aswing.Container(_loc2_).isFocusCycleRoot())
         {
            _loc3_ = null;
            if(org.aswing.Container(_loc2_).isFocusTraversalPolicyProvider())
            {
               _loc4_ = org.aswing.Container(_loc2_);
               _loc8_ = _loc4_.getFocusTraversalPolicy();
               if(found.value)
               {
                  _loc3_ = _loc8_.getLastComponent(_loc4_);
               }
               else
               {
                  found.value = _loc4_.isAncestorOf(aComponent);
                  if(found.value)
                  {
                     if(aComponent == _loc8_.getFirstComponent(_loc4_))
                     {
                        _loc3_ = null;
                     }
                     else
                     {
                        _loc3_ = _loc8_.getComponentBefore(_loc4_,aComponent);
                     }
                  }
               }
            }
            else
            {
               _loc3_ = this.findComponentBefore(org.aswing.Container(_loc2_),aComponent,found);
            }
            if(_loc3_ != null)
            {
               return _loc3_;
            }
         }
         else if(found.value)
         {
            if(this.accept(_loc2_))
            {
               return _loc2_;
            }
         }
         _loc7_ = _loc7_ - 1;
      }
      if(found.value)
      {
         if(this.accept(aContainer))
         {
            return aContainer;
         }
      }
      else if(aContainer == aComponent)
      {
         found.value = true;
      }
      return null;
   }
   function checkContainerComponent(aContainer, aComponent)
   {
      if(aContainer == null || aComponent == null)
      {
         trace(aContainer + " and aComponent cannot be null");
         throw new Error("aContainer and aComponent cannot be null");
      }
      if(!aContainer.isFocusTraversalPolicyProvider() && !aContainer.isFocusCycleRoot())
      {
         trace(aContainer + " should be focus cycle root or focus traversal policy provider");
         throw new Error("aContainer should be focus cycle root or focus traversal policy provider");
      }
      if(aContainer.isFocusCycleRoot() && !aComponent.isFocusCycleRootOfContainer(aContainer))
      {
         trace("aContainer is not a focus cycle root of aComponent");
         throw new Error("aContainer is not a focus cycle root of aComponent");
      }
   }
   function accept(aComponent)
   {
      if(!(aComponent.isVisible() && aComponent.isDisplayable() && aComponent.isFocusable() && aComponent.isEnabled()))
      {
         return false;
      }
      return true;
   }
}
