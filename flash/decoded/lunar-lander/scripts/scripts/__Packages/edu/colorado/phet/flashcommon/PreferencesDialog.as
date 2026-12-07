class edu.colorado.phet.flashcommon.PreferencesDialog extends edu.colorado.phet.flashcommon.CommonDialog
{
   var cancelButton;
   var common;
   var detailsButton;
   var highContrastCheck;
   var highContrastState;
   var okButton;
   var statisticsCheck;
   var statisticsState;
   var tabHandler;
   var updateState;
   var updatesCheck;
   var updatesInstallationButton;
   var updatesSimButton;
   var window;
   function PreferencesDialog()
   {
      super("preferences",_level0.common.strings["get"]("PhETPreferences","PhET Preferences"));
      this.common.preferences.load();
      this.updateState = false;
      this.statisticsState = false;
      this.highContrastState = false;
      this.window.getContentPane().setLayout(new org.aswing.SoftBoxLayout(org.aswing.SoftBoxLayout.Y_AXIS));
      var _loc6_ = new org.aswing.JPanel(new org.aswing.SoftBoxLayout(org.aswing.SoftBoxLayout.Y_AXIS));
      _loc6_.setBorder(new org.aswing.border.EmptyBorder(null,new org.aswing.Insets(5,5,5,5)));
      var _loc4_ = new org.aswing.JPanel(new org.aswing.SoftBoxLayout(org.aswing.SoftBoxLayout.Y_AXIS));
      _loc4_.setName(this.common.strings["get"]("Updates","Updates"));
      _loc4_.setBorder(new org.aswing.border.TitledBorder(new org.aswing.border.EmptyBorder(null,new org.aswing.Insets(5,5,5,5)),this.common.strings["get"]("Updates","Updates")));
      this.updatesCheck = new org.aswing.JCheckBox(this.common.strings["get"]("CheckUpdates","Automatically check for updates"));
      this.updatesCheck.addEventListener(org.aswing.Component.ON_CLICKED,org.aswing.util.Delegate.create(this,this.updateToggle));
      if(this.updateState != this.common.preferences.userAllowsUpdates())
      {
         this.updatesCheck.click();
      }
      _loc4_.append(this.updatesCheck);
      _loc4_.append(new org.aswing.JSpacer(5,5));
      this.updatesSimButton = new org.aswing.JButton(this.common.strings["get"]("CheckSimUpdates","Check for simulation update..."));
      this.updatesSimButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.updatesSimClicked));
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.updatesSimButton,_loc4_);
      if(this.common.fromFullInstallation())
      {
         _loc4_.append(new org.aswing.JSpacer(5,5));
         this.updatesInstallationButton = new org.aswing.JButton(this.common.strings["get"]("CheckInstallationUpdates","Check for PhET Offline Website Installer update..."));
         this.updatesInstallationButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.updatesInstallationClicked));
         edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.updatesInstallationButton,_loc4_);
      }
      _loc4_.append(new org.aswing.JSpacer(5,5));
      var _loc3_ = new org.aswing.JPanel(new org.aswing.SoftBoxLayout(org.aswing.SoftBoxLayout.Y_AXIS));
      _loc3_.setName(this.common.strings["get"]("Privacy","Privacy"));
      _loc3_.setBorder(new org.aswing.border.TitledBorder(new org.aswing.border.EmptyBorder(null,new org.aswing.Insets(5,5,5,5)),this.common.strings["get"]("Privacy","Privacy")));
      var _loc10_ = "";
      var _loc8_ = "<a href=\'{0}\'>PhET</a> is made freely available through grants which ";
      _loc8_ += "require us to collect a minimal amount of anonymous information to help document the amount of use ";
      _loc8_ += "of PhET sims and to better serve our users\' update needs.";
      _loc10_ += this.common.strings["get"]("PrivacyRequirement",_loc8_,["asfunction:_level0.common.openExternalLink,http://" + edu.colorado.phet.flashcommon.FlashCommon.getMainServer() + ""]);
      var _loc5_ = new org.aswing.JTextArea(_loc10_,0,20);
      _loc5_.setHtml(true);
      _loc5_.setEditable(false);
      _loc5_.setCSS(edu.colorado.phet.flashcommon.FlashCommon.LINK_STYLE_SHEET);
      _loc5_.setWordWrap(true);
      _loc5_.setWidth(50);
      _loc5_.setBackground(this.common.backgroundColor);
      var _loc12_ = org.aswing.ASTextFormat.getDefaultASTextFormat();
      _loc12_.setAlign(org.aswing.ASTextFormat.CENTER);
      _loc5_.setTextFormat(_loc12_);
      _loc3_.append(_loc5_);
      _loc3_.append(new org.aswing.JSpacer(5,5));
      this.statisticsCheck = new org.aswing.JCheckBox(this.common.strings["get"]("AllowMessages","Allow sending of information to PhET"));
      this.statisticsCheck.addEventListener(org.aswing.Component.ON_CLICKED,org.aswing.util.Delegate.create(this,this.statisticsToggle));
      if(this.statisticsState != _level0.preferences.userAllowsStatistics())
      {
         this.statisticsCheck.click();
      }
      _loc3_.append(this.statisticsCheck);
      _loc3_.append(new org.aswing.JSpacer(5,5));
      this.detailsButton = new org.aswing.JButton(this.common.strings["get"]("Details","Details") + "...");
      this.detailsButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.detailsClicked));
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.detailsButton,_loc3_);
      _loc3_.append(new org.aswing.JSpacer(5,5));
      var _loc7_ = new org.aswing.JPanel(new org.aswing.SoftBoxLayout(org.aswing.SoftBoxLayout.Y_AXIS));
      _loc7_.append(new org.aswing.JSpacer(5,5));
      this.highContrastCheck = new org.aswing.JCheckBox(this.common.strings["get"]("HighContrast","High Contrast Colors"));
      this.highContrastCheck.addEventListener(org.aswing.Component.ON_CLICKED,org.aswing.util.Delegate.create(this,this.highContrastToggle));
      if(_level0.highContrast)
      {
         this.highContrastCheck.click();
      }
      _loc7_.append(this.highContrastCheck);
      _loc7_.append(new org.aswing.JSpacer(5,5));
      _loc6_.append(_loc4_);
      _loc6_.append(_loc3_);
      _loc6_.append(_loc7_);
      this.window.getContentPane().append(_loc6_);
      var _loc9_ = new org.aswing.JPanel(new org.aswing.BoxLayout());
      this.okButton = new org.aswing.JButton(this.common.strings["get"]("OK","OK"));
      this.okButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.okClicked));
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.okButton,_loc9_);
      this.cancelButton = new org.aswing.JButton(this.common.strings["get"]("Cancel","Cancel"));
      this.cancelButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.cancelClicked));
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.cancelButton,_loc9_);
      this.window.getContentPane().append(new org.aswing.JSpacer(5,5));
      var _loc11_ = new org.aswing.JPanel(new org.aswing.CenterLayout());
      _loc11_.append(_loc9_);
      this.window.getContentPane().append(_loc11_);
      this.window.getContentPane().append(new org.aswing.JSpacer(5,5));
      this.displayMe();
      _level0.preferences.unload();
   }
   function setupTabHandler()
   {
      this.tabHandler.addAsWingCheckBox(this.updatesCheck);
      this.tabHandler.addAsWingButton(this.updatesSimButton);
      if(this.updatesInstallationButton)
      {
         this.tabHandler.addAsWingButton(this.updatesInstallationButton);
      }
      this.tabHandler.addAsWingCheckBox(this.statisticsCheck);
      this.tabHandler.addAsWingButton(this.detailsButton);
      this.tabHandler.addAsWingCheckBox(this.highContrastCheck);
      this.tabHandler.addAsWingButton(this.okButton);
      this.tabHandler.addAsWingButton(this.cancelButton);
   }
   function reCheck()
   {
      _level0.preferences.load();
      if(this.updateState != _level0.preferences.userAllowsUpdates())
      {
         this.updatesCheck.click();
      }
      if(this.statisticsState != _level0.preferences.userAllowsStatistics())
      {
         this.statisticsCheck.click();
      }
      if(this.highContrastState != _level0.highContrast)
      {
         this.highContrastCheck.click();
      }
      this.common.preferences.unload();
   }
   function closeClicked(src)
   {
      this.onClose();
   }
   function updateToggle(src)
   {
      _level0.preferencesDialog.updateState = !_level0.preferencesDialog.updateState;
      this.updatesCheck.setSelected(_level0.preferencesDialog.updateState);
      this.debug("updateState toggled to " + _level0.preferencesDialog.updateState.toString() + "\n");
   }
   function statisticsToggle(src)
   {
      _level0.preferencesDialog.statisticsState = !_level0.preferencesDialog.statisticsState;
      this.statisticsCheck.setSelected(_level0.preferencesDialog.statisticsState);
      this.debug("statisticsState toggled to " + _level0.preferencesDialog.statisticsState.toString() + "\n");
   }
   function highContrastToggle(src)
   {
      this.highContrastState = !this.highContrastState;
      this.highContrastCheck.setSelected(this.highContrastState);
      this.debug("highContrastState toggled to " + this.highContrastState.toString() + "\n");
   }
   function updatesSimClicked(src)
   {
      this.common.updateHandler.manualCheckSim();
   }
   function updatesInstallationClicked(src)
   {
      this.common.updateHandler.manualCheckInstallation();
   }
   function detailsClicked(src)
   {
      edu.colorado.phet.flashcommon.CommonDialog.openStatisticsDetailsDialog();
   }
   function agreementClicked(src)
   {
      edu.colorado.phet.flashcommon.CommonDialog.openAgreementDialog();
   }
   function cancelClicked(src)
   {
      this.manualClose();
   }
   function okClicked(src)
   {
      this.common.preferences.setPrivacy(_level0.preferencesDialog.updateState,_level0.preferencesDialog.statisticsState);
      if(this.highContrastState != _level0.highContrast)
      {
         _level0.highContrastFunction(this.highContrastState);
      }
      this.manualClose();
   }
   function manualOpen()
   {
      super.manualOpen();
      this.reCheck();
   }
}
